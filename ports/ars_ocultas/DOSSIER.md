# Dossier: Ars Ocultas (`ars_ocultas`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ars_ocultas-1.21.1-2.6.2.jar`
- **SHA-512:** `4a673096a2d0b9a5a83aca2747a8a08211205ed40875b4c22061f774146d9d4fff9c872e2c1b6b59e5fef2d1bf3b3a08732f22743ade4e0a82ba08636dc701a5`
- **Size:** 82,755 bytes
- **Loader:** neoforge | **Version:** 2.6.2
- **License:** GNU Lesser General Public License v3.0 → **Policy:** `ARR_USE_JAR`
- **Authors:** mystchonky
- **URL:** https://github.com/dphaldes/Ars-Ocultas/issues
- **Dependencies:** ars_nouveau, occultism
- **Totals:** 46 classes, 1 blockstates, 1 item models, 10 en_us lang keys

## Description

Ars Nouveau empowered by Occultism

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/ars_ocultas/`**: `recipe`: 4, `recipes`: 1, `loot_table`: 1
- **`data/minecraft/`**: `tags`: 2

## Asset Inventory (`assets/`)

- **`assets/ars_ocultas/`**: `textures`: 6, `models`: 2, `lang`: 2, `blockstates`: 1, `sounds.json`: 1

## Recipe Types

- `ars_nouveau:imbuement`: 2
- `ars_nouveau:enchanting_apparatus`: 2
- `occultism:ritual`: 1

## Top Java Packages

- `com.mystchonky.arsocultas.init` (8 classes)
- `com.mystchonky.arsocultas.content.spirit_jar` (7 classes)
- `com.mystchonky.arsocultas.foundation.network` (6 classes)
- `com.mystchonky.arsocultas.data` (5 classes)
- `com.mystchonky.arsocultas.content.altar` (5 classes)
- `com.mystchonky.arsocultas.data.client` (3 classes)
- `com.mystchonky.arsocultas` (3 classes)
- `com.mystchonky.arsocultas.content.familiar` (3 classes)
- `com.mystchonky.arsocultas.foundation` (2 classes)
- `com.mystchonky.arsocultas.data.recipe` (2 classes)
- `com.mystchonky.arsocultas.content` (2 classes)

## Key Java Classes (Sample)

### block_entities
- `com/mystchonky/arsocultas/foundation/TickingBlockEntity`
- `com/mystchonky/arsocultas/init/BlockEntityRegistrar`
- `com/mystchonky/arsocultas/content/altar/AltarBlockEntity`

### network
- `com/mystchonky/arsocultas/foundation/network/MessageHandler`
- `com/mystchonky/arsocultas/foundation/network/Network`
- `com/mystchonky/arsocultas/foundation/network/Message`

### events
- `com/mystchonky/arsocultas/foundation/network/MessageHandler`
- `com/mystchonky/arsocultas/init/RegisterEvents`
- `com/mystchonky/arsocultas/content/DocumentationHandler`
- `com/mystchonky/arsocultas/content/EventHandler`

### recipes
- `com/mystchonky/arsocultas/data/recipe/ImbuementProvider`
- `com/mystchonky/arsocultas/data/recipe/EnchantingAppProvider`

### config
- `com/mystchonky/arsocultas/Config`

