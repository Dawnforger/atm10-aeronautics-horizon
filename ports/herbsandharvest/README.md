# Mama's Herbs and Harvest (Horizon Port)

An unofficial, alpha clean-room Rust port to [Horizon](https://playhorizon.dev) of **Mama's Herbs and Harvest** (`herbsandharvest`)
(original mod All Rights Reserved, https://mamailes.com/herbs/herbs.html).

- **Mode:** `native` (`portable` native-1)
- **License Policy:** All Rights Reserved (`ARR_USE_JAR`) — zero upstream assets copied into `mod/assets/`; layers real assets passively via `[[jar]]` (`herbsandharvest-1.21.1-24.jar`, SHA-512 `b2e404800392f8ddbffe3ee47053ef5cd8c8feb6e23581317acffdc683122955ee08e3f304587fdb2b3e403ebc7f30a005cab16a03cd72673c9b341e76eb79ef`) with clean-room Horizon 26.4.1 shims (`389` `items/*.json`, `44` `blockstates/*.json` overrides, `blocks.json` atlas, `91` missing `en_us.json` keys).
- **Horizon Pin:** `nightly-2026-12-25-0342a42` (`0342a42`, MC `26.4.1`)
- **Registry Parity:** **143** blocks, **389** total items (**344** standalone + **45** block items), 7 block entity types, 2 non-BE interactive block parts, cauldron interactions, animal milking, sand-to-salt-basin shoveling, and `/herbsandharvest` commands.
- **Data Parity:** **196** crafting/smelting recipes (MC 26.4.1 flat format, all `#c:` tags resolved), **143** block loot tables (MC 26.4.1 schema), **11** tags (`5` `herbsandharvest` + `6` `minecraft`).

## Original Assets (`[[jar]]` Layer)

`herbsandharvest-1.21.1-24.jar` is hosted on CurseForge rather than Modrinth, so `cargo-horizon-mod check <file.hmod>` reports only the missing Modrinth SHA-512 lookup when checked standalone; the jar is verified by SHA-512 locally under `~/.local/share/horizon/jars/`.
