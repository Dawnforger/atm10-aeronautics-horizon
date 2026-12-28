# Dossier: Dyenamics and Friends (`dyenamicsandfriends`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/dyenamicsandfriends-1.21.1-2.2.2.jar`
- **SHA-512:** `0b215893d6695b3eac98fbfd9909ca3725f30aacdf574f8f4eff016bc44948da85d2b161c56e5b4e29f19764a662357217a3f2583c2b8b689a7fa7a22e472ce9`
- **Size:** 8,361,784 bytes
- **Loader:** neoforge | **Version:** 1.21.1-2.2.2
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** https://github.com/JDKDigital/dyenamicsandfriends/issues
- **Dependencies:** dyenamics, luminax, productivemetalworks
- **Totals:** 70 classes, 900 blockstates, 882 item models, 2090 en_us lang keys

## Description

Adds compatibility between Dyenamics new colors and a large range of other mods

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/botanypots/`**: `tags`: 2
- **`data/c/`**: `tags`: 13
- **`data/cookingforblockheads/`**: `tags`: 17
- **`data/dyenamicsandfriends/`**: `tags`: 4, `recipe`: 1
- **`data/luminax/`**: `tags`: 24
- **`data/minecraft/`**: `tags`: 16
- **`data/productivemetalworks/`**: `tags`: 12

## Asset Inventory (`assets/`)

- **`assets/another_furniture/`**: `textures`: 18
- **`assets/dyenamicsandfriends/`**: `models`: 4202, `textures`: 1539, `blockstates`: 900, `lang`: 2
- **`assets/minecraft/`**: `atlases`: 2

## Recipe Types

- `minecraft:crafting_shapeless`: 1

## Top Java Packages

- `cy.jdkdigital.dyenamicsandfriends.compat` (31 classes)
- `cy.jdkdigital.dyenamicsandfriends.datagen` (6 classes)
- `cy.jdkdigital.dyenamicsandfriends.common.block.furnish` (5 classes)
- `cy.jdkdigital.dyenamicsandfriends.client.render.furnish` (3 classes)
- `cy.jdkdigital.dyenamicsandfriends.common.block.entity.furnish` (3 classes)
- `cy.jdkdigital.dyenamicsandfriends.event` (3 classes)
- `cy.jdkdigital.dyenamicsandfriends.loot.condition` (3 classes)
- `cy.jdkdigital.dyenamicsandfriends.client.render.comforts` (2 classes)
- `cy.jdkdigital.dyenamicsandfriends.common.block.comforts` (2 classes)
- `cy.jdkdigital.dyenamicsandfriends.common.block.create` (2 classes)
- `cy.jdkdigital.dyenamicsandfriends.common.block.entity.comforts` (2 classes)
- `cy.jdkdigital.dyenamicsandfriends.registry` (2 classes)
- `cy.jdkdigital.dyenamicsandfriends.common.block.clayworks` (1 classes)
- `cy.jdkdigital.dyenamicsandfriends.common.block.elevatorid` (1 classes)
- `cy.jdkdigital.dyenamicsandfriends.common.block.entity.elevatorid` (1 classes)
- `cy.jdkdigital.dyenamicsandfriends.common.block` (1 classes)
- `cy.jdkdigital.dyenamicsandfriends` (1 classes)
- `cy.jdkdigital.dyenamicsandfriends.loot` (1 classes)

## Key Java Classes (Sample)

### block_entities
- `cy/jdkdigital/dyenamicsandfriends/client/render/comforts/DyenamicsHammockBlockEntityRenderer`
- `cy/jdkdigital/dyenamicsandfriends/client/render/comforts/DyenamicsSleepingBagBlockEntityRenderer`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/comforts/DyenamicsHammockBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/comforts/DyenamicsSleepingBagBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/elevatorid/DyenamicsElevatorBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/furnish/DyenamicsAmphoraBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/furnish/DyenamicsPlateBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/furnish/DyenamicsShowcaseBlockEntity`

### blocks
- `cy/jdkdigital/dyenamicsandfriends/common/block/clayworks/DyenamicsGlassDoorBlock`
- `cy/jdkdigital/dyenamicsandfriends/common/block/comforts/DyenamicsHammockBlock`
- `cy/jdkdigital/dyenamicsandfriends/common/block/comforts/DyenamicsSleepingBagBlock`
- `cy/jdkdigital/dyenamicsandfriends/common/block/create/DyenamicsSailBlock`
- `cy/jdkdigital/dyenamicsandfriends/common/block/create/DyenamicsTableCloth`
- `cy/jdkdigital/dyenamicsandfriends/common/block/elevatorid/DyenamicsElevatorBlock`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/comforts/DyenamicsHammockBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/comforts/DyenamicsSleepingBagBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/elevatorid/DyenamicsElevatorBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/furnish/DyenamicsAmphoraBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/furnish/DyenamicsPlateBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/furnish/DyenamicsShowcaseBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/furnish/DyenamicsAmphora`
- `cy/jdkdigital/dyenamicsandfriends/common/block/furnish/DyenamicsCarpetOnStairs`
- `cy/jdkdigital/dyenamicsandfriends/common/block/furnish/DyenamicsCarpetOnTrapdoor`
- `cy/jdkdigital/dyenamicsandfriends/common/block/furnish/DyenamicsPlate`
- `cy/jdkdigital/dyenamicsandfriends/common/block/furnish/DyenamicsShowcase`
- `cy/jdkdigital/dyenamicsandfriends/common/block/TintedDyenamicStainedGlassBlock`

### entities
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/comforts/DyenamicsHammockBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/comforts/DyenamicsSleepingBagBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/elevatorid/DyenamicsElevatorBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/furnish/DyenamicsAmphoraBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/furnish/DyenamicsPlateBlockEntity`
- `cy/jdkdigital/dyenamicsandfriends/common/block/entity/furnish/DyenamicsShowcaseBlockEntity`

### events
- `cy/jdkdigital/dyenamicsandfriends/event/ClientSetup`
- `cy/jdkdigital/dyenamicsandfriends/event/EventHandler`
- `cy/jdkdigital/dyenamicsandfriends/event/ModEventHandler`

