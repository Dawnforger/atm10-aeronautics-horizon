# Dossier: Jonn's Trophies (`trophymanager`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/trophymanager-1.21.1-3.0.0.jar`
- **SHA-512:** `eb1b9b5439fc693dcf9e7f071cc14379e3b1021eaf4265507bc5193698feb8c5e7b876646b1fc91b4580daf11bdc0c0aff2afcf144888bdf5b4deab4c1153b0a`
- **Size:** 111,105 bytes
- **Loader:** neoforge | **Version:** 1.21.1-3.0.0
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** -
- **Dependencies:** none
- **Totals:** 39 classes, 1 blockstates, 1 item models, 13 en_us lang keys

## Description

Highly configurable trophies for all entities and items

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/curios/`**: `tags`: 1
- **`data/minecraft/`**: `tags`: 1
- **`data/trophymanager/`**: `data_maps`: 3, `tags`: 2, `loot_table`: 1, `recipe`: 1

## Asset Inventory (`assets/`)

- **`assets/trophymanager/`**: `lang`: 2, `blockstates`: 1, `models`: 1, `textures`: 1

## Recipe Types

- `trophymanager:item_trophy`: 1

## Top Java Packages

- `cy.jdkdigital.trophymanager` (6 classes)
- `cy.jdkdigital.trophymanager.init` (5 classes)
- `cy.jdkdigital.trophymanager.compat.jei` (4 classes)
- `cy.jdkdigital.trophymanager.common.crafting` (3 classes)
- `cy.jdkdigital.trophymanager.common.datamap` (3 classes)
- `cy.jdkdigital.trophymanager.compat` (3 classes)
- `cy.jdkdigital.trophymanager.client.gui` (2 classes)
- `cy.jdkdigital.trophymanager.common.entity` (2 classes)
- `cy.jdkdigital.trophymanager.common.item` (2 classes)
- `cy.jdkdigital.trophymanager.data` (2 classes)
- `cy.jdkdigital.trophymanager.network` (2 classes)
- `cy.jdkdigital.trophymanager.client.render.block` (1 classes)
- `cy.jdkdigital.trophymanager.client.render.entity` (1 classes)
- `cy.jdkdigital.trophymanager.client.render.item` (1 classes)
- `cy.jdkdigital.trophymanager.common.block` (1 classes)
- `cy.jdkdigital.trophymanager.common.blockentity` (1 classes)

## Key Java Classes (Sample)

### menus_screens
- `cy/jdkdigital/trophymanager/client/gui/TrophyScreen`

### blocks
- `cy/jdkdigital/trophymanager/client/render/block/TrophyBlockEntityRenderer`
- `cy/jdkdigital/trophymanager/common/block/TrophyBlock`
- `cy/jdkdigital/trophymanager/init/ModBlocks`

### block_entities
- `cy/jdkdigital/trophymanager/client/render/block/TrophyBlockEntityRenderer`
- `cy/jdkdigital/trophymanager/common/blockentity/TrophyBlockEntity`

### entities
- `cy/jdkdigital/trophymanager/client/render/entity/PlayerTrophyRenderer`
- `cy/jdkdigital/trophymanager/common/entity/RenderPlayer`
- `cy/jdkdigital/trophymanager/common/entity/TrophyPose`

### items
- `cy/jdkdigital/trophymanager/client/render/item/TrophyItemStackRenderer`
- `cy/jdkdigital/trophymanager/common/item/TrophyItem`

### network
- `cy/jdkdigital/trophymanager/network/PacketOpenGui`
- `cy/jdkdigital/trophymanager/network/PacketUpdateTrophy`

### events

### config
- `cy/jdkdigital/trophymanager/TrophyManagerConfig`

