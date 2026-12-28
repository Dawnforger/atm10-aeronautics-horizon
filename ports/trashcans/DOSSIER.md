# Dossier: Trash Cans (`trashcans`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/trashcans-1.1.2-neoforge-mc1.21.jar`
- **SHA-512:** `77596fa36ed03564bdd290871d4987f8e7b24a626de99b1e23536a00e6400d0c6d4a6c528462338c88554817e7963308b0be97d1a2d55c9c138083a54ca2f36c`
- **Size:** 169,363 bytes
- **Loader:** neoforge | **Version:** 1.1.2
- **License:** All rights reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** SuperMartijn642
- **URL:** https://www.curseforge.com/minecraft/mc-mods/trash-cans
- **Dependencies:** supermartijn642configlib, supermartijn642corelib
- **Totals:** 54 classes, 4 blockstates, 4 item models, 34 en_us lang keys

## Description

Trash Cans adds Trash Cans which can be used to void items, liquids and energy!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/minecraft/`**: `tags`: 1
- **`data/trashcans/`**: `advancement`: 6, `loot_table`: 4, `recipe`: 4

## Asset Inventory (`assets/`)

- **`assets/minecraft/`**: `atlases`: 1
- **`assets/trashcans/`**: `lang`: 12, `textures`: 12, `models`: 9, `blockstates`: 4

## Recipe Types

- `minecraft:crafting_shaped`: 3
- `minecraft:crafting_shapeless`: 1

## Top Java Packages

- `com.supermartijn642.trashcans.screen` (11 classes)
- `com.supermartijn642.trashcans` (10 classes)
- `com.supermartijn642.trashcans.generators` (7 classes)
- `com.supermartijn642.trashcans.packet` (6 classes)
- `com.supermartijn642.trashcans.screen.components` (6 classes)
- `com.supermartijn642.trashcans.compat.mekanism` (5 classes)
- `com.supermartijn642.trashcans.filter` (5 classes)
- `com.supermartijn642.trashcans.compat.jei` (3 classes)
- `com.supermartijn642.trashcans.compat` (1 classes)

## Key Java Classes (Sample)

### block_entities
- `com/supermartijn642/trashcans/TrashCanBlockEntity`

### events
- `com/supermartijn642/trashcans/TrashCanResourceHandlers`
- `com/supermartijn642/trashcans/compat/jei/GhostIngredientHandler`

### config
- `com/supermartijn642/trashcans/TrashCansConfig`

### network
- `com/supermartijn642/trashcans/packet/PacketChangeEnergyLimit`
- `com/supermartijn642/trashcans/packet/PacketChangeItemFilter`
- `com/supermartijn642/trashcans/packet/PacketChangeLiquidFilter`
- `com/supermartijn642/trashcans/packet/PacketToggleEnergyLimit`
- `com/supermartijn642/trashcans/packet/PacketToggleItemWhitelist`
- `com/supermartijn642/trashcans/packet/PacketToggleLiquidWhitelist`

### menus_screens
- `com/supermartijn642/trashcans/screen/EnergyTrashCanContainer`
- `com/supermartijn642/trashcans/screen/EnergyTrashCanScreen`
- `com/supermartijn642/trashcans/screen/ItemTrashCanContainer`
- `com/supermartijn642/trashcans/screen/ItemTrashCanScreen`
- `com/supermartijn642/trashcans/screen/LiquidTrashCanContainer`
- `com/supermartijn642/trashcans/screen/LiquidTrashCanScreen`
- `com/supermartijn642/trashcans/screen/TrashCanContainer`
- `com/supermartijn642/trashcans/screen/TrashCanScreen`
- `com/supermartijn642/trashcans/screen/TrashCanWidgetContainerScreen`
- `com/supermartijn642/trashcans/screen/UltimateTrashCanContainer`
- `com/supermartijn642/trashcans/screen/UltimateTrashCanScreen`
- `com/supermartijn642/trashcans/screen/components/ArrowButton`
- `com/supermartijn642/trashcans/screen/components/CheckBox`
- `com/supermartijn642/trashcans/screen/components/DeletedItemsList`
- `com/supermartijn642/trashcans/screen/components/WhitelistButton`

