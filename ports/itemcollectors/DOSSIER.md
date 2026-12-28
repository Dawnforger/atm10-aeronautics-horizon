# Dossier: Item Collectors (`itemcollectors`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/itemcollectors-1.1.10-neoforge-mc1.21.jar`
- **SHA-512:** `b461d38d4ed846ca2755d33d4d51ce7a58aa30370a175acf65dcaa1226f6faf6c8e724012a42dd58c4f2bd75b7051c09425a0bf52423ccd9424af1eb8e3fb3a6`
- **Size:** 100,837 bytes
- **Loader:** neoforge | **Version:** 1.1.10
- **License:** All rights reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** SuperMartijn642
- **URL:** https://www.curseforge.com/minecraft/mc-mods/item-collectors
- **Dependencies:** supermartijn642configlib, supermartijn642corelib
- **Totals:** 31 classes, 2 blockstates, 2 item models, 15 en_us lang keys

## Description

Item Collectors adds Collectors which collect items in a specified range! Item Collectors range can be changed and items can be whitelisted or blacklisted!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/itemcollectors/`**: `advancement`: 2, `loot_table`: 2, `recipe`: 2
- **`data/minecraft/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/itemcollectors/`**: `textures`: 7, `lang`: 6, `models`: 5, `blockstates`: 2
- **`assets/minecraft/`**: `atlases`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 2

## Top Java Packages

- `com.supermartijn642.itemcollectors.screen` (10 classes)
- `com.supermartijn642.itemcollectors.packet` (9 classes)
- `com.supermartijn642.itemcollectors` (6 classes)
- `com.supermartijn642.itemcollectors.generators` (6 classes)

## Key Java Classes (Sample)

### block_entities
- `com/supermartijn642/itemcollectors/CollectorBlockEntity`
- `com/supermartijn642/itemcollectors/CollectorBlockEntityRenderer`

### config
- `com/supermartijn642/itemcollectors/ItemCollectorsConfig`

### network
- `com/supermartijn642/itemcollectors/packet/PacketDecreaseXRange`
- `com/supermartijn642/itemcollectors/packet/PacketDecreaseYRange`
- `com/supermartijn642/itemcollectors/packet/PacketDecreaseZRange`
- `com/supermartijn642/itemcollectors/packet/PacketIncreaseXRange`
- `com/supermartijn642/itemcollectors/packet/PacketIncreaseYRange`
- `com/supermartijn642/itemcollectors/packet/PacketIncreaseZRange`
- `com/supermartijn642/itemcollectors/packet/PacketToggleDurability`
- `com/supermartijn642/itemcollectors/packet/PacketToggleShowArea`
- `com/supermartijn642/itemcollectors/packet/PacketToggleWhitelist`

### menus_screens
- `com/supermartijn642/itemcollectors/screen/AdvancedCollectorContainer`
- `com/supermartijn642/itemcollectors/screen/AdvancedCollectorScreen`
- `com/supermartijn642/itemcollectors/screen/ArrowButton`
- `com/supermartijn642/itemcollectors/screen/BasicCollectorScreen`
- `com/supermartijn642/itemcollectors/screen/DummySlot`
- `com/supermartijn642/itemcollectors/screen/DurabilityButton`
- `com/supermartijn642/itemcollectors/screen/ShowAreaButton`
- `com/supermartijn642/itemcollectors/screen/WhitelistButton`

