# Testing Report: Relics (`relics`)

- **Horizon target:** `nightly-2026-12-25-0342a42` (MC `26.4.1`, `api = "0.2"`, `native-1`)
- **Asset policy:** `ARR_USE_JAR` (verified `[[jar]]` layer SHA-512 `79be8b34...`; zero upstream ARR files copied into `mod/assets/`)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/relics.hmod` (52,618 bytes, 67 entries, SHA-256 `fbbcf98cf92e897c888736ebc93647d8093cb2ea55c3f91399cbe383c8c992ad`)
- **Declared blocks:** `0` (`RelicsBlocks` registers zero blocks upstream; `phantom_block` is an unused jar asset)

## Deep Audit Fixes Applied

1. **Authentic `[[jar]]` asset layering (fixed shadowing & narrowed `take`):** Removed procedural 16×16 PNGs, dummy `models/item/*.json`, minimal 35-key `lang/en_us.json` (which had `"Chef Hat"` instead of `"Chef's Hat"`), and 69 stale `*_flawless`/`*_2d`/`*_3d` item defs. `.hmod` now bundles **only** the 25 clean-room MC 26.4.1 `assets/relics/items/*.json` files, and `[[jar]] take` is narrowed to `["assets/relics/textures/item", "assets/relics/models/item", "assets/relics/lang", "assets/relics/sounds", "assets/relics/sounds.json"]` — excluding the 16 unused upstream `gui/tooltip/frame/*/frame.png` sheets (`160x1728` without `.mcmeta` `height`), `shaders/`, `particles/`, and unused `phantom_block`, while keeping all 170 valid item textures (`.png` + `.png.mcmeta`), models, sounds, and all 547 `en_us.json` lang keys (`arr_leaks=0`).
2. **Item template & food component fixes:**
   - All 20 relics changed from placeable `"template": "minecraft:emerald_block"` → non-placeable `"template": "minecraft:paper"` (`max_stack_size: 1`, `rarity: "uncommon"`).
   - `relic_experience_bottle` changed to `"template": "minecraft:experience_bottle"` (glint + thrown potion dispense behavior).
   - `raw_meatball` and `cooked_meatball` now include `"minecraft:consumable": {"sound": "minecraft:entity.generic.eat"}` alongside `"minecraft:food"` so they are edible in MC 26.4.1.
3. **Creative tab added:** `data/relics/horizon/creative_tab/relics.json` (`title: "itemGroup.relics"`, `icon: "relics:midnight_mantle"`, all 25 items), matching upstream `RelicsCreativeTabs`.
4. **Playable progression & combat/passive parity:**
   - Added `/relics upgrade <ability:word>`, `/relics maximize`, `/relics minimize`, and ability listing in `/relics info`.
   - Fixed `chef_hat` display name to `"Chef's Hat"`.
   - Added `living_fall` hook (Springy Boot + Glitchy Mantle fall reduction), `player_xp_change` hook + `award_relic_xp` multi-relic XP sharing (`experience_disperser`), outgoing damage scaling (`ring_of_the_seven_deadly_sins` + `midnight_mantle`), `glitchy_mantle` dodge roll, `hunting_belt` + `rider_flute` resistance, `shield_of_retaliation` + `sphere_of_self_sacrifice` active right-click abilities, scaled `chorus_staff` blink height, and expanded passive auras (`roller_skate`, `cut_glass_boot`, `ghostly_mantle`, `midnight_mantle` night check, `piglin_mask`, scaled `leafy_mantle` & in-water `jellyfish_necklace`).

## Checks Run

1. **Pure-Rust logic tests (`tests/logic/`):** `17 passed; 0 failed`
   - All 7 scaling models + inverse round-trips
   - Catalog integrity (20 relics, 5 misc/food, 10 mob effect kinds), resource IDs, short/full lookup
   - Cumulative XP curve (`initial_cost=100`, `step=100`), max-level clamping, upgrade/reset refund, `maximize`/`minimize` round-trip
   - Deterministic reroll, compact component codec (`v1|...`) round-trip across all 20 relics, chest loot pools
   - Food values, damage/heal/jump/fall/outgoing/dispersion/blink/dodge math bounds, command action verbs
2. **Horizon `FakeHost` SDK tests (`mod/`):** `9 passed; 0 failed`
   - Clean registration, command count & valid typed placeholder audit (`<relic:id>`, `<ability:word>`, `<amount:integer>`)
   - `/relics list`, console refusal, non-`/relics` passthrough, component round-trip
   - Cached `ActiveRelics` damage/outgoing/fall/heal/jump math, `"Chef's Hat"` lang alignment, logout cache cleanup
3. **Package & check (`bash ports/relics/check.sh`):** `PASS`
   - Nightly compatibility: **portable** (`native-1`), `0` warnings
   - `67` entries (`25` clean-room `assets/relics/items/*.json`, `25` `horizon/item/*.json`, `1` `horizon/creative_tab/relics.json`, `5` recipes, `4` tags)
   - `data/` namespaces: `['minecraft', 'relics']`; `assets/` namespaces: `['relics']`
   - `jar relics 0.12.11 (79be8b34655a): verified`
4. **Texture audit (`scaffold/texture_audit.py relics`):** `PASS`
   - `tex=100% ok=True blk=0/0 itm=25/25 furn=0 fb=0 ldr=0(up:18) mtex=0 arr=0`
   - `lang.sources = ["jar:assets/relics/lang/en_us.json"]`, `creative_tabs_total = 1`, `raw_creative_tab_titles = []`, `missing_item_keys = 0`
5. **Headless live spec (`tests/headless_spec.json`):**
   - Ready for `@verifier` re-run (`40` steps): covers `list`, `give`, `info`, `level set`, `upgrade camouflage`, `experience add`, `reroll`, `reset`, `maximize`, `minimize`, `assert_inventory` on all `/give` items (`cooked_meatball`, `raw_meatball`, `relic_experience_bottle`, `golden_tooth`, `pet_bone`, `midnight_mantle`, `shield_of_retaliation`, `sphere_of_self_sacrifice`, `chef_hat`), `/relics give relics:chef_hat` asserting `"Chef's Hat"`, and forbids `failed to load mod.*relics`, `panicked at.*relics`, `using the missing texture for relics:`, `mod relics: invalid data file`, and `recipes: invalid ingredient.*relics:`.
