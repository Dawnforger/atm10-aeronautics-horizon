# Dossier: Universal Sawmill (`sawmill`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/sawmill-1.21-1.8.1-neoforge.jar`
- **SHA-512:** `8531d70d8d79f975ad772d42cf487f5164584c6cb62c106b136b97c42802d9b00c37a6d70e66e3c035d54320aa6e8178b897aea47e038f578734070a514530ab`
- **Size:** 455,580 bytes
- **Loader:** neoforge | **Version:** 1.21-1.8.1
- **License:** Supplementaries Team License v.1.5 → **Policy:** `ARR_USE_JAR`
- **Authors:** MehVahdJukaar
- **URL:** https://github.com/MehVahdJukaar/sawmill/issues
- **Dependencies:** moonlight
- **Totals:** 41 classes, 1 blockstates, 1 item models, 8 en_us lang keys

## Description

Simple, Elegant, Universal Sawmill

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/minecraft/`**: `tags`: 2
- **`data/sawmill/`**: `moonlight`: 14, `rs_pieces_spawn_counts`: 14, `rs_pool_additions`: 14, `structure`: 13, `loot_table`: 4, `advancement`: 1, `kubejs`: 1, `recipe`: 1, `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/sawmill/`**: `textures`: 20, `lang`: 11, `sounds`: 6, `models`: 3, `sounds.json`: 1, `blockstates`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 1

## Top Java Packages

- `net.mehvahdjukaar.sawmill` (21 classes)
- `net.mehvahdjukaar.sawmill.trades` (6 classes)
- `net.mehvahdjukaar.sawmill.integration.emi` (4 classes)
- `net.mehvahdjukaar.sawmill.integration.rei` (4 classes)
- `net.mehvahdjukaar.sawmill.integration.jei` (2 classes)
- `net.mehvahdjukaar.sawmill.integration` (1 classes)
- `net.mehvahdjukaar.sawmill.mixins` (1 classes)
- `net.mehvahdjukaar.sawmill.mixins.neoforge` (1 classes)
- `net.mehvahdjukaar.sawmill.platform` (1 classes)

## Key Java Classes (Sample)

### config
- `net/mehvahdjukaar/sawmill/CommonConfigs`

### events
- `net/mehvahdjukaar/sawmill/mixins/TagManagerHackMixin`
- `net/mehvahdjukaar/sawmill/mixins/neoforge/RecipeManagerMixin`

