# Dossier: Silent Gear Metalworks (`sgearmetalworks`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/sgearmetalworks-1.21.1-1.5.0.jar`
- **SHA-512:** `1762936cdbcb928bbeb9bc1eb3e83e9b24829cfaa9974cb9d5725f880991dfa602d027d2c41780641ba3988553e934a0537eebf480df6783747683e688a38421`
- **Size:** 638,209 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.5.0
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** https://github.com/JDKDigital/productivemetalworks/issues
- **Dependencies:** productivemetalworks, silentgear, silentgems
- **Totals:** 41 classes, 29 blockstates, 65 item models, 132 en_us lang keys

## Description

Makes Silent Gear parts crafting require foundry casting for meltable materials

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 38
- **`data/minecraft/`**: `tags`: 1
- **`data/productivebees/`**: `productivebees`: 1
- **`data/productivemetalworks/`**: `recipe`: 206, `advancement`: 4, `data_maps`: 1
- **`data/sgearmetalworks/`**: `recipe`: 143, `silentgear_materials`: 2, `tags`: 2, `loot_table`: 1
- **`data/silentgear/`**: `recipe`: 70, `silentgear_materials`: 39, `silentgear_traits`: 1
- **`data/silentgems/`**: `silentgear_materials`: 21

## Asset Inventory (`assets/`)

- **`assets/productivebees/`**: `textures`: 4
- **`assets/productivemetalworks/`**: `patchouli_books`: 2
- **`assets/sgearmetalworks/`**: `textures`: 180, `models`: 94, `blockstates`: 29, `lang`: 3

## Recipe Types

- `productivemetalworks:item_melting`: 135
- `productivemetalworks:item_casting`: 105
- `silentgear:compound_part`: 69
- `sgearmetalworks:sg_gear_casting`: 35
- `silentgear:gear_crafting`: 30
- `productivemetalworks:block_casting`: 28
- `productivemetalworks:fluid_alloying`: 6
- `silentgear:shaped_gear_crafting`: 6
- `minecraft:crafting_shapeless`: 4
- `productivebees:advanced_beehive`: 1

## Top Java Packages

- `cy.jdkdigital.sgearmetalworks.datagen` (19 classes)
- `cy.jdkdigital.sgearmetalworks.registry` (8 classes)
- `cy.jdkdigital.sgearmetalworks.event` (4 classes)
- `cy.jdkdigital.sgearmetalworks` (2 classes)
- `cy.jdkdigital.sgearmetalworks.datagen.recipe` (2 classes)
- `cy.jdkdigital.sgearmetalworks.integration.jei` (2 classes)
- `cy.jdkdigital.sgearmetalworks.recipe` (2 classes)
- `cy.jdkdigital.sgearmetalworks.util` (2 classes)

## Key Java Classes (Sample)

### config
- `cy/jdkdigital/sgearmetalworks/Config`

### recipes
- `cy/jdkdigital/sgearmetalworks/datagen/recipe/GearComponentIngredient`
- `cy/jdkdigital/sgearmetalworks/datagen/recipe/SilentGearCastingRecipeBuilder`
- `cy/jdkdigital/sgearmetalworks/recipe/SilentGearCastingRecipe`

### events
- `cy/jdkdigital/sgearmetalworks/event/ClientEventHandler`
- `cy/jdkdigital/sgearmetalworks/event/EventHandler`
- `cy/jdkdigital/sgearmetalworks/event/ModEventHandler`

### blocks

### items

