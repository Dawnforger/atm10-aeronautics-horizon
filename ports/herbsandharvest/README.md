# Mama's Herbs and Harvest (Horizon Port)

An unofficial, alpha clean-room Rust port to [Horizon](https://playhorizon.dev) of **Mama's Herbs and Harvest** (`herbsandharvest`)
(original mod All Rights Reserved, https://mamailes.com/herbs/herbs.html).

- **Mode:** `native` (`portable` native-1)
- **License Policy:** All Rights Reserved (`ARR_USE_JAR`) — zero upstream assets copied; ships clean-room procedural 16×16 placeholder textures, models, blockstates, item definitions, and title-cased `en_us.json`.
- **Horizon Pin:** `nightly-2026-12-25-0342a42` (`0342a42`, MC `26.4.1`)
- **Registry Parity:** 143 blocks, 389 total items (344 standalone + 45 block items), 7 block entity types, 2 non-BE interactive block parts, cauldron interactions, animal milking, sand-to-salt-basin shoveling, and `/herbsandharvest` commands.

## Original Assets (Optional Local Layer)

`herbsandharvest-1.21.1-24.jar` (SHA-512 `b2e404800392f8ddbffe3ee47053ef5cd8c8feb6e23581317acffdc683122955ee08e3f304587fdb2b3e403ebc7f30a005cab16a03cd72673c9b341e76eb79ef`) is hosted on CurseForge rather than Modrinth, so `[[jar]]` is omitted from `horizon-mod.toml` to keep `cargo-horizon-mod check` passing cleanly offline. Players who own the original jar can layer its passive assets locally via `cargo horizon-mod use-jar <path-to-jar> --take assets/herbsandharvest`.
