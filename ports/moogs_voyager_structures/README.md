# moogs_voyager_structures (Horizon Port)

An unofficial, alpha port to [Horizon](https://playhorizon.dev) of **Moog's Voyager Structures** (`mvs` `5.1.3`)
by FinnDog (credits: Built by Phantax) — <https://github.com/Moog-s-Mods/MoogsVoyagerStructures>.

- **Mode:** `content`
- **License / Asset Policy:** `ARR_USE_JAR` strictly enforced (upstream jar metadata declares `LGPL-3.0-only`).
  Zero upstream files from `assets/` or `data/mvs/structure/*.nbt` are bundled in the `.hmod`; the player's local jar is layered via `[[jar]]` (`take = ["data/mvs/structure", "data/mvs/tags", "assets/mvs"]`, exact SHA-512).
- **Horizon Pin:** `nightly-2026-12-25-0342a42` (`0342a42`, MC `26.4.1`)
- **Converted Data:** 130 structures, 116 structure sets, 170 template pools, 13 processor lists, 32 loot tables (vanilla items only), and 16 clean-room `#mvs:c/*` vanilla biome tags.
