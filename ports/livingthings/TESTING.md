# Testing — Living Things (`livingthings`)

- **Horizon Pin:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC `26.4.1`, API `0.2`)
- **Asset Policy:** `ARR_USE_JAR` (CC BY-NC-ND 4.0 — zero upstream textures/models/sounds/lang/patchouli copied into `mod/` or `.hmod`; verified via `[[jar]]` layer)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 8 passed, 0 failed |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 3 passed, 0 failed |
| 3 | Content generator (`tools/build_content.py`) | Data | PASS — 21 entities, 1 block, 37 items, 18 recipes, 11 tags, 25 spawn modifiers, 21 loot tables |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS — `livingthings.hmod` (79,112 bytes, `portable`, `jar verified`) |
| 5 | Headless `horizon-client --headless --control` | Live | Pending orchestrator wave `native-build` (spec ready in `tests/headless_spec.json`) |

## Verified Behavior
- **Pure rules (`tests/logic/src/lib.rs`):**
  - ID validation & normalization (`ostrich` -> `livingthings:ostrich`)
  - All 20 entity specs match upstream config defaults (HP, speed, attack damage, dimensions, spawn categories)
  - All 11 foods and 5 raw→cooked meat pairs match `ModFoods.java`
  - Banana drop rule matches `BlockEvents.onBlockBreak` (45% chance on jungle leaves; blocked by creative/spectator, Silk Touch, or Shears)
  - Ancient Blaze ritual (Jack o'Lantern atop 2 Glowstone blocks) & Baby Ender Dragon ritual (Dragon Egg atop vertical Purpur Pillar under open sky, 10 lightning bolts in radius-6 ring)
  - Ostrich Nest interaction & random-tick hatching state machine (`egg=false/true`, `hatch=0->1->2->hatched`)
  - Lexicon guide text, 6 project links, Nether Knight named weapon lists, `time_of_day_fraction`
  - Deterministic SplitMix64 RNG repeatability and bounds
- **Horizon SDK (`mod/src/lib.rs`):**
  - Clean registration of `OstrichNestPart` (`BlockPart::random_tick`), cached `BlockKey`/`ItemKey` for `block_drops`, and all 10 `/livingthings` commands on `FakeHost`
  - Command dispatch for `livingthings`, `list`, `ritual`, `info <target:id>`, and project links (`github`, `issue`, `wiki`, `discord`, `curseforge`, `modrinth`)
  - Deterministic `State` RNG and queued hatchling spawn drain
- **ARR Compliance Audit:**
  - Verified `dist/livingthings.hmod` contains 0 entries under `textures/`, `models/`, `sounds/`, `lang/`, `patchouli_books/`, or `blockstates/`, and 0 `.png`/`.ogg` files.
  - Only 38 minimal clean-room 26.4.1 `assets/livingthings/items/*.json` model references are bundled alongside the verified `[[jar]]` entry.
