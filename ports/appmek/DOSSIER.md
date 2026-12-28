# Dossier: Applied Mekanistics (`appmek`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/Applied-Mekanistics-1.6.3.jar`
- **SHA-512:** `1a693c3c05862805bd88cf1265fd4b9b98b2da4efe986c9ff26efa0e675df14373983ffdf7ededb26f07864b6702fabc299ac1a06fb8fa35de0b341b596dbf9b`
- **Size:** 149,709 bytes
- **Loader:** neoforge | **Version:** 1.6.3
- **License:** See GitHub repository for details → **Policy:** `ARR_USE_JAR`
- **Authors:** ramidzkh
- **URL:** https://github.com/AppliedEnergistics/Applied-Mekanistics#readme
- **Dependencies:** ae2, mekanism
- **Totals:** 49 classes, 0 blockstates, 12 item models, 15 en_us lang keys

## Description

Use Mekanism resources through your ME network

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/appmek/`**: `recipe`: 41, `advancement`: 11, `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/ae2/`**: `screens`: 1
- **`assets/appmek/`**: `models`: 18, `textures`: 14, `lang`: 10

## Recipe Types

- `ae2:storage_cell_upgrade`: 20
- `minecraft:crafting_shapeless`: 10
- `ae2:storage_cell_disassembly`: 10
- `minecraft:crafting_shaped`: 1

## Top Java Packages

- `me.ramidzkh.mekae2.ae2` (10 classes)
- `me.ramidzkh.mekae2` (9 classes)
- `me.ramidzkh.mekae2.data` (8 classes)
- `me.ramidzkh.mekae2.ae2.stack` (5 classes)
- `me.ramidzkh.mekae2.integration.jei` (4 classes)
- `me.ramidzkh.mekae2.integration.emi` (3 classes)
- `me.ramidzkh.mekae2.item` (3 classes)
- `me.ramidzkh.mekae2.qio` (3 classes)
- `me.ramidzkh.mekae2.integration.jade` (2 classes)
- `me.ramidzkh.mekae2.mixin` (2 classes)

## Key Java Classes (Sample)

### items
- `me/ramidzkh/mekae2/AMItems`
- `me/ramidzkh/mekae2/item/ChemicalStorageCell`
- `me/ramidzkh/mekae2/item/package-info`
- `me/ramidzkh/mekae2/item/ChemicalPortableCellItem`

### events
- `me/ramidzkh/mekae2/ae2/stack/ChemicalHandlerFacade`
- `me/ramidzkh/mekae2/mixin/MEInventoryHandlerMixin`
- `me/ramidzkh/mekae2/mixin/CondenserMEStorageMixin`

