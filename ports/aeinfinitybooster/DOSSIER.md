# Dossier: AEInfinityBooster (`aeinfinitybooster`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/aeinfinitybooster-neoforge-1.21.1-1.0.0.58.jar`
- **SHA-512:** `3e09e02562d4764829f9bd106367e550b847407e1edadb9f88cb7f1bf62c3cb2c19ded43aaf3f67a8dfd833b44eb80e34ca06c0d7871e9a9ad1d67ea608057ce`
- **Size:** 30,454 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.0.0.58
- **License:** GNU Lesser General Public License → **Policy:** `ARR_USE_JAR`
- **Authors:** Hexeption
- **URL:** -
- **Dependencies:** ae2
- **Totals:** 15 classes, 0 blockstates, 2 item models, 4 en_us lang keys

## Description

Adds Infinite Range Card and Dimension Card to AE2

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/aeinfinitybooster/`**: `advancement`: 2, `recipe`: 2

## Asset Inventory (`assets/`)

- **`assets/aeinfinitybooster/`**: `lang`: 11, `models`: 2, `textures`: 2

## Recipe Types

- `minecraft:crafting_shaped`: 2

## Top Java Packages

- `uk.co.hexeption.aeinfinitybooster.mixins` (6 classes)
- `uk.co.hexeption.aeinfinitybooster.setup` (2 classes)
- `uk.co.hexeption.aeinfinitybooster` (2 classes)
- `uk.co.hexeption.aeinfinitybooster.item` (2 classes)
- `uk.co.hexeption.aeinfinitybooster.datagen` (2 classes)
- `uk.co.hexeption.aeinfinitybooster.config` (1 classes)

## Key Java Classes (Sample)

### events
- `uk/co/hexeption/aeinfinitybooster/mixins/MixinWirelessTerminalMenuHost`
- `uk/co/hexeption/aeinfinitybooster/mixins/MixinWirelessMenu`
- `uk/co/hexeption/aeinfinitybooster/mixins/MixinWirelessBlockEntity`
- `uk/co/hexeption/aeinfinitybooster/mixins/MixinWirelessAccessPointScreen`
- `uk/co/hexeption/aeinfinitybooster/mixins/MixinRestrictedInputSlot`

### block_entities
- `uk/co/hexeption/aeinfinitybooster/mixins/MixinWirelessBlockEntity`

### items
- `uk/co/hexeption/aeinfinitybooster/setup/ModItems`
- `uk/co/hexeption/aeinfinitybooster/item/InfinityCard`
- `uk/co/hexeption/aeinfinitybooster/item/DimensionCard`

### config
- `uk/co/hexeption/aeinfinitybooster/config/AEInfinityBoosterConfig`

