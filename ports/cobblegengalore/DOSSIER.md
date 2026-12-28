# Dossier: Cobblegen Galore (`cobblegengalore`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/cobblegengalore-1.21.1-0.2.9.jar`
- **SHA-512:** `529af287a9cf8ad4aa0d9b423c67e98e4a450875e42161458e663440d0fb7e60b3641a3957da29d22dbeeb1ca266b0c6d41cc05186e831bc115bee85b6068e02`
- **Size:** 88,880 bytes
- **Loader:** neoforge | **Version:** 1.21.1-0.2.9
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** -
- **Dependencies:** none
- **Totals:** 12 classes, 7 blockstates, 7 item models, 10 en_us lang keys

## Description

Adds block generator blocks for cobble and other block generators

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/cobblegengalore/`**: `recipe`: 30, `loot_table`: 7, `tags`: 1
- **`data/minecraft/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/cobblegengalore/`**: `textures`: 23, `models`: 15, `blockstates`: 7, `lang`: 3

## Recipe Types

- `cobblegengalore:blockgen`: 23
- `minecraft:crafting_shaped`: 7

## Top Java Packages

- `cy.jdkdigital.cobblegengalore` (3 classes)
- `cy.jdkdigital.cobblegengalore.common.recipe` (2 classes)
- `cy.jdkdigital.cobblegengalore.compat.jei` (2 classes)
- `cy.jdkdigital.cobblegengalore.client.render` (1 classes)
- `cy.jdkdigital.cobblegengalore.common.block` (1 classes)
- `cy.jdkdigital.cobblegengalore.common.block.entity` (1 classes)
- `cy.jdkdigital.cobblegengalore.event` (1 classes)
- `cy.jdkdigital.cobblegengalore.util` (1 classes)

## Key Java Classes (Sample)

### block_entities
- `cy/jdkdigital/cobblegengalore/client/render/BlockGenBlockEntityRenderer`
- `cy/jdkdigital/cobblegengalore/common/block/entity/BlockGenBlockEntity`

### blocks
- `cy/jdkdigital/cobblegengalore/common/block/BlockGenBlock`
- `cy/jdkdigital/cobblegengalore/common/block/entity/BlockGenBlockEntity`

### entities
- `cy/jdkdigital/cobblegengalore/common/block/entity/BlockGenBlockEntity`

### recipes
- `cy/jdkdigital/cobblegengalore/common/recipe/BlockGenRecipe`

### config
- `cy/jdkdigital/cobblegengalore/Config`

### events
- `cy/jdkdigital/cobblegengalore/event/ClientEventHandler`

