# Dossier: Tree Tap (`treetap`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/treetap-1.21.1-0.4.6.jar`
- **SHA-512:** `1cbe5140866c676317c2aa2604878ccbf39b92266a2a0d2fd53579571d49ea4c4e337b42d3d4e424df50e8256ac2c14b3721e91c12d056d1ac2b6b9e4139ea91`
- **Size:** 83,361 bytes
- **Loader:** neoforge | **Version:** 1.21.1-0.4.6
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** -
- **Dependencies:** none
- **Totals:** 29 classes, 4 blockstates, 1 item models, 8 en_us lang keys

## Description

Extract stuff from tree trunks.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/minecraft/`**: `tags`: 2
- **`data/treetap/`**: `recipe`: 10, `tags`: 5, `loot_table`: 3

## Asset Inventory (`assets/`)

- **`assets/treetap/`**: `textures`: 11, `models`: 5, `blockstates`: 4, `lang`: 2, `particles`: 1

## Recipe Types

- `treetap:tap_extract`: 9
- `minecraft:crafting_shaped`: 1

## Top Java Packages

- `cy.jdkdigital.treetap.common.block` (5 classes)
- `cy.jdkdigital.treetap.client.particle` (3 classes)
- `cy.jdkdigital.treetap.common.block.entity` (3 classes)
- `cy.jdkdigital.treetap.event` (3 classes)
- `cy.jdkdigital.treetap.util` (3 classes)
- `cy.jdkdigital.treetap.client.render.block` (2 classes)
- `cy.jdkdigital.treetap.common.recipe` (2 classes)
- `cy.jdkdigital.treetap.compat.jade` (2 classes)
- `cy.jdkdigital.treetap.compat.jei` (2 classes)
- `cy.jdkdigital.treetap` (2 classes)
- `cy.jdkdigital.treetap.common.item` (1 classes)
- `cy.jdkdigital.treetap.compat` (1 classes)

## Key Java Classes (Sample)

### blocks
- `cy/jdkdigital/treetap/client/render/block/SapCollectorBlockEntityRenderer`
- `cy/jdkdigital/treetap/common/block/entity/SapCollectorBlockEntity`
- `cy/jdkdigital/treetap/common/block/entity/TapBlockEntity`
- `cy/jdkdigital/treetap/common/block/SapCollectorBlock`
- `cy/jdkdigital/treetap/common/block/TapBlock`

### block_entities
- `cy/jdkdigital/treetap/client/render/block/SapCollectorBlockEntityRenderer`
- `cy/jdkdigital/treetap/common/block/entity/SapCollectorBlockEntity`
- `cy/jdkdigital/treetap/common/block/entity/TapBlockEntity`
- `cy/jdkdigital/treetap/compat/jade/TapBlockEntityProvider`

### entities
- `cy/jdkdigital/treetap/common/block/entity/SapCollectorBlockEntity`
- `cy/jdkdigital/treetap/common/block/entity/TapBlockEntity`

### items
- `cy/jdkdigital/treetap/common/item/TapItem`

### recipes
- `cy/jdkdigital/treetap/common/recipe/TapExtractRecipe`

### events
- `cy/jdkdigital/treetap/compat/CompatHandler`
- `cy/jdkdigital/treetap/event/ClientSetup`
- `cy/jdkdigital/treetap/event/EventHandler`
- `cy/jdkdigital/treetap/event/ModEventHandler`

