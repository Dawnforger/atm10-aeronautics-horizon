# Dossier: Simple Magnets (`simplemagnets`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/simplemagnets-1.1.12c-neoforge-mc1.21.jar`
- **SHA-512:** `8bf6f1928aef3ccbd0289f24397655b38c4e07f1d261a4e6d94057ef982705227df947b021981e26249d21d1f734507a792c94270a3ee065530d598a5d261c00`
- **Size:** 146,262 bytes
- **Loader:** neoforge | **Version:** 1.1.12+c
- **License:** All rights reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** SuperMartijn642
- **URL:** https://www.curseforge.com/minecraft/mc-mods/simple-magnets
- **Dependencies:** supermartijn642configlib, supermartijn642corelib
- **Totals:** 61 classes, 2 blockstates, 4 item models, 38 en_us lang keys

## Description

Simple Magnets adds Magnets that pickup items around the player!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/curios/`**: `tags`: 1
- **`data/minecraft/`**: `tags`: 1
- **`data/simplemagnets/`**: `advancement`: 4, `recipe`: 4, `curios`: 2, `loot_table`: 2

## Asset Inventory (`assets/`)

- **`assets/minecraft/`**: `atlases`: 1
- **`assets/simplemagnets/`**: `textures`: 16, `lang`: 6, `models`: 6, `blockstates`: 2

## Recipe Types

- `minecraft:crafting_shaped`: 4

## Top Java Packages

- `com.supermartijn642.simplemagnets.gui` (19 classes)
- `com.supermartijn642.simplemagnets` (15 classes)
- `com.supermartijn642.simplemagnets.packets.magnet` (11 classes)
- `com.supermartijn642.simplemagnets.packets.demagnetization_coil` (9 classes)
- `com.supermartijn642.simplemagnets.generators` (7 classes)

## Key Java Classes (Sample)

### block_entities
- `com/supermartijn642/simplemagnets/DemagnetizationCoilBlockEntity`
- `com/supermartijn642/simplemagnets/DemagnetizationCoilBlockEntityRenderer`

### menus_screens
- `com/supermartijn642/simplemagnets/gui/BaseDemagnetizationCoilContainer`
- `com/supermartijn642/simplemagnets/gui/BaseDemagnetizationCoilContainerScreen`
- `com/supermartijn642/simplemagnets/gui/CheckBox`
- `com/supermartijn642/simplemagnets/gui/DemagnetizationCoilContainer`
- `com/supermartijn642/simplemagnets/gui/DemagnetizationCoilContainerScreen`
- `com/supermartijn642/simplemagnets/gui/DummySlot`
- `com/supermartijn642/simplemagnets/gui/DurabilityButton`
- `com/supermartijn642/simplemagnets/gui/FilteredDemagnetizationCoilContainer`
- `com/supermartijn642/simplemagnets/gui/FilteredDemagnetizationCoilContainerScreen`
- `com/supermartijn642/simplemagnets/gui/MagnetContainer`
- `com/supermartijn642/simplemagnets/gui/MagnetContainerScreen`
- `com/supermartijn642/simplemagnets/gui/PlusMinusButton`
- `com/supermartijn642/simplemagnets/gui/ShowRangeButton`
- `com/supermartijn642/simplemagnets/gui/UpDownArrowButton`
- `com/supermartijn642/simplemagnets/gui/WhitelistButton`

### events
- `com/supermartijn642/simplemagnets/ItemSpawnHandler`

### network
- `com/supermartijn642/simplemagnets/packets/demagnetization_coil/PacketDecreaseXRange`
- `com/supermartijn642/simplemagnets/packets/demagnetization_coil/PacketDecreaseYRange`
- `com/supermartijn642/simplemagnets/packets/demagnetization_coil/PacketDecreaseZRange`
- `com/supermartijn642/simplemagnets/packets/demagnetization_coil/PacketIncreaseXRange`
- `com/supermartijn642/simplemagnets/packets/demagnetization_coil/PacketIncreaseYRange`
- `com/supermartijn642/simplemagnets/packets/demagnetization_coil/PacketIncreaseZRange`
- `com/supermartijn642/simplemagnets/packets/demagnetization_coil/PacketToggleDurability`
- `com/supermartijn642/simplemagnets/packets/demagnetization_coil/PacketToggleShowRange`
- `com/supermartijn642/simplemagnets/packets/demagnetization_coil/PacketToggleWhitelist`
- `com/supermartijn642/simplemagnets/packets/magnet/PacketDecreaseItemRange`
- `com/supermartijn642/simplemagnets/packets/magnet/PacketDecreaseXpRange`
- `com/supermartijn642/simplemagnets/packets/magnet/PacketIncreaseItemRange`
- `com/supermartijn642/simplemagnets/packets/magnet/PacketIncreaseXpRange`
- `com/supermartijn642/simplemagnets/packets/magnet/PacketItemInfo`
- `com/supermartijn642/simplemagnets/packets/magnet/PacketToggleItems`
- `com/supermartijn642/simplemagnets/packets/magnet/PacketToggleMagnet`
- `com/supermartijn642/simplemagnets/packets/magnet/PacketToggleMagnetDurability`
- `com/supermartijn642/simplemagnets/packets/magnet/PacketToggleMagnetMessage`
- `com/supermartijn642/simplemagnets/packets/magnet/PacketToggleMagnetWhitelist`
- `com/supermartijn642/simplemagnets/packets/magnet/PacketToggleXp`

### items
- `com/supermartijn642/simplemagnets/packets/magnet/PacketToggleItems`

### config
- `com/supermartijn642/simplemagnets/SMConfig`

