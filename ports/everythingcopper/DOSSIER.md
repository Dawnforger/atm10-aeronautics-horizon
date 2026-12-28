# Dossier: Everything is Copper (`everythingcopper`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/everythingcopper-1.21.1-2.4.5.jar`
- **SHA-512:** `1ee693866bfd4e059340ff6d609b23bc8e28bd0054c4a980a46d1e7beb90ff361d1201647c1482d2d45be150ba37fbea8861c8d307f3b63b5996ac4804fa201e`
- **Size:** 620,493 bytes
- **Loader:** neoforge | **Version:** 1.21.1-2.4.5
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** -
- **Dependencies:** none
- **Totals:** 67 classes, 130 blockstates, 353 item models, 356 en_us lang keys

## Description

Adds everything in copper to make some use of that absurdly abundant ore

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 5
- **`data/everythingcopper/`**: `loot_table`: 98, `recipe`: 98, `advancements`: 24, `advancement`: 21, `loot_modifiers`: 9, `damage_type`: 4, `tags`: 3
- **`data/minecraft/`**: `tags`: 23
- **`data/neoforge/`**: `data_maps`: 2, `loot_modifiers`: 1

## Asset Inventory (`assets/`)

- **`assets/everythingcopper/`**: `models`: 545, `textures`: 190, `blockstates`: 130, `lang`: 5, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shapeless`: 38
- `minecraft:crafting_shaped`: 22
- `productivebees:block_conversion`: 16
- `everythingcopper:scrape`: 10
- `everythingcopper:wax_on`: 10
- `minecraft:blasting`: 1
- `minecraft:smelting`: 1

## Top Java Packages

- `cy.jdkdigital.everythingcopper.common.block` (13 classes)
- `cy.jdkdigital.everythingcopper.init` (11 classes)
- `cy.jdkdigital.everythingcopper.common.item` (9 classes)
- `cy.jdkdigital.everythingcopper.crafting.recipe` (5 classes)
- `cy.jdkdigital.everythingcopper.common.block.entity` (4 classes)
- `cy.jdkdigital.everythingcopper.common.entity` (3 classes)
- `cy.jdkdigital.everythingcopper.event` (3 classes)
- `cy.jdkdigital.everythingcopper.client.render.entity` (2 classes)
- `cy.jdkdigital.everythingcopper.common.container` (2 classes)
- `cy.jdkdigital.everythingcopper.datagen` (2 classes)
- `cy.jdkdigital.everythingcopper.event.loot` (2 classes)
- `cy.jdkdigital.everythingcopper` (2 classes)
- `cy.jdkdigital.everythingcopper.integration` (2 classes)
- `cy.jdkdigital.everythingcopper.util` (2 classes)
- `cy.jdkdigital.everythingcopper.client.render.blockentity` (1 classes)
- `cy.jdkdigital.everythingcopper.common.condition` (1 classes)
- `cy.jdkdigital.everythingcopper.common.effect` (1 classes)
- `cy.jdkdigital.everythingcopper.datagen.recipes` (1 classes)
- `cy.jdkdigital.everythingcopper.inventory` (1 classes)

## Key Java Classes (Sample)

### block_entities
- `cy/jdkdigital/everythingcopper/client/render/blockentity/WeatheringStationRenderer`
- `cy/jdkdigital/everythingcopper/common/block/entity/CopperHopperBlockEntity`
- `cy/jdkdigital/everythingcopper/common/block/entity/WeatheringStationBlockEntity`

### entities
- `cy/jdkdigital/everythingcopper/client/render/entity/CopperGolemRenderer`
- `cy/jdkdigital/everythingcopper/common/block/entity/CopperHopperBlockEntity`
- `cy/jdkdigital/everythingcopper/common/block/entity/WeatheringStationBlockEntity`
- `cy/jdkdigital/everythingcopper/common/entity/CopperGolem`
- `cy/jdkdigital/everythingcopper/common/entity/IWeatheringEntity`

### blocks
- `cy/jdkdigital/everythingcopper/common/block/CopperAnvil`
- `cy/jdkdigital/everythingcopper/common/block/CopperBars`
- `cy/jdkdigital/everythingcopper/common/block/CopperButton`
- `cy/jdkdigital/everythingcopper/common/block/CopperCauldron`
- `cy/jdkdigital/everythingcopper/common/block/CopperChain`
- `cy/jdkdigital/everythingcopper/common/block/CopperHopper`
- `cy/jdkdigital/everythingcopper/common/block/CopperLadder`
- `cy/jdkdigital/everythingcopper/common/block/CopperLantern`
- `cy/jdkdigital/everythingcopper/common/block/CopperPressurePlate`
- `cy/jdkdigital/everythingcopper/common/block/CopperRail`
- `cy/jdkdigital/everythingcopper/common/block/entity/CopperHopperBlockEntity`
- `cy/jdkdigital/everythingcopper/common/block/entity/WeatheringStationBlockEntity`
- `cy/jdkdigital/everythingcopper/common/block/IWeatheringBlock`
- `cy/jdkdigital/everythingcopper/common/block/WeatheringStation`
- `cy/jdkdigital/everythingcopper/init/ModBlocks`

### menus_screens
- `cy/jdkdigital/everythingcopper/common/container/ManualItemHandler`
- `cy/jdkdigital/everythingcopper/common/container/ManualSlotItemHandler`

### events
- `cy/jdkdigital/everythingcopper/common/container/ManualItemHandler`
- `cy/jdkdigital/everythingcopper/common/container/ManualSlotItemHandler`
- `cy/jdkdigital/everythingcopper/event/ClientSetup`
- `cy/jdkdigital/everythingcopper/event/EventHandler`
- `cy/jdkdigital/everythingcopper/event/loot/CopperBlockLootModifier`
- `cy/jdkdigital/everythingcopper/event/loot/CopperItemLootModifier`
- `cy/jdkdigital/everythingcopper/event/ModEventHandler`

### items
- `cy/jdkdigital/everythingcopper/common/item/CopperArmorItem`
- `cy/jdkdigital/everythingcopper/common/item/CopperAxeItem`
- `cy/jdkdigital/everythingcopper/common/item/CopperHoeItem`
- `cy/jdkdigital/everythingcopper/common/item/CopperHorseArmorItem`
- `cy/jdkdigital/everythingcopper/common/item/CopperPickaxeItem`
- `cy/jdkdigital/everythingcopper/common/item/CopperShearsItem`
- `cy/jdkdigital/everythingcopper/common/item/CopperShovelItem`
- `cy/jdkdigital/everythingcopper/common/item/CopperSwordItem`
- `cy/jdkdigital/everythingcopper/common/item/ICopperItem`
- `cy/jdkdigital/everythingcopper/init/ModItems`

### recipes
- `cy/jdkdigital/everythingcopper/crafting/recipe/ScrapeRecipe`
- `cy/jdkdigital/everythingcopper/crafting/recipe/WaxOnRecipe`
- `cy/jdkdigital/everythingcopper/crafting/recipe/WeatheringRecipe`

