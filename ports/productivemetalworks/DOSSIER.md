# Dossier: Productive Metalworks (`productivemetalworks`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/productivemetalworks-1.21.1-1.15.1.jar`
- **SHA-512:** `4057f946fe943a30c99a660f831ac40a30576b350a54325f7d833780ea23fab3b7e133ea9ab0c6dffd57e3be799127bafa80cd1a0c3dcf210bd03baedb07c888`
- **Size:** 3,033,210 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.15.1
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** https://github.com/JDKDigital/productivemetalworks/issues
- **Dependencies:** productivebees, productivelib
- **Totals:** 123 classes, 148 blockstates, 159 item models, 376 en_us lang keys

## Description

Look, it's hot metal! Just the way daddy used to make it.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 66
- **`data/minecraft/`**: `tags`: 1
- **`data/neoforge/`**: `loot_modifiers`: 1
- **`data/productivemetalworks/`**: `recipe`: 1118, `advancement`: 147, `loot_table`: 103, `tags`: 15, `data_maps`: 4, `damage_type`: 1, `patchouli_books`: 1

## Asset Inventory (`assets/`)

- **`assets/productivemetalworks/`**: `models`: 338, `blockstates`: 148, `textures`: 121, `lang`: 7, `patchouli_books`: 4, `ponder`: 3

## Recipe Types

- `productivemetalworks:item_melting`: 423
- `productivemetalworks:item_casting`: 410
- `productivemetalworks:block_casting`: 122
- `minecraft:crafting_shapeless`: 114
- `minecraft:crafting_shaped`: 30
- `productivemetalworks:fluid_alloying`: 16
- `minecraft:blasting`: 1
- `clayworks:baking`: 1
- `minecraft:smelting`: 1

## Top Java Packages

- `cy.jdkdigital.productivemetalworks.common.block.entity` (19 classes)
- `cy.jdkdigital.productivemetalworks.datagen` (17 classes)
- `cy.jdkdigital.productivemetalworks.common.block` (14 classes)
- `cy.jdkdigital.productivemetalworks.recipe` (11 classes)
- `cy.jdkdigital.productivemetalworks.registry` (10 classes)
- `cy.jdkdigital.productivemetalworks.util` (10 classes)
- `cy.jdkdigital.productivemetalworks.integration.jei` (6 classes)
- `cy.jdkdigital.productivemetalworks.client.render.block` (5 classes)
- `cy.jdkdigital.productivemetalworks.event` (5 classes)
- `cy.jdkdigital.productivemetalworks.common.datamap` (4 classes)
- `cy.jdkdigital.productivemetalworks.common.menu` (4 classes)
- `cy.jdkdigital.productivemetalworks.datagen.recipe` (4 classes)
- `cy.jdkdigital.productivemetalworks.integration.jade` (3 classes)
- `cy.jdkdigital.productivemetalworks.integration.ponder` (3 classes)
- `cy.jdkdigital.productivemetalworks.client.screen` (2 classes)
- `cy.jdkdigital.productivemetalworks` (2 classes)
- `cy.jdkdigital.productivemetalworks.common.damagesource` (1 classes)
- `cy.jdkdigital.productivemetalworks.integration.jei.ingredient` (1 classes)
- `cy.jdkdigital.productivemetalworks.integration.ponder.scenes` (1 classes)
- `cy.jdkdigital.productivemetalworks.network` (1 classes)

## Key Java Classes (Sample)

### blocks
- `cy/jdkdigital/productivemetalworks/client/render/block/CastingBlockEntityRenderer`
- `cy/jdkdigital/productivemetalworks/client/render/block/FoundryCapacitorBlockEntityRenderer`
- `cy/jdkdigital/productivemetalworks/client/render/block/FoundryControllerBlockEntityRenderer`
- `cy/jdkdigital/productivemetalworks/client/render/block/FoundryTankBlockEntityRenderer`
- `cy/jdkdigital/productivemetalworks/client/render/block/FoundryTapBlockEntityRenderer`
- `cy/jdkdigital/productivemetalworks/common/block/CastingBasinBlock`
- `cy/jdkdigital/productivemetalworks/common/block/CastingTableBlock`
- `cy/jdkdigital/productivemetalworks/common/block/entity/CastingBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryCapacitorBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryControllerBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryDrainBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryTankBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryTapBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/FireBricksBlock`
- `cy/jdkdigital/productivemetalworks/common/block/FoundryCapacitorBlock`
- `cy/jdkdigital/productivemetalworks/common/block/FoundryControllerBlock`
- `cy/jdkdigital/productivemetalworks/common/block/FoundryDrainBlock`
- `cy/jdkdigital/productivemetalworks/common/block/FoundryTankBlock`
- `cy/jdkdigital/productivemetalworks/common/block/FoundryTapBlock`
- `cy/jdkdigital/productivemetalworks/common/block/FoundryWindowBlock`
- `cy/jdkdigital/productivemetalworks/common/block/HeatingCoilBlock`
- `cy/jdkdigital/productivemetalworks/common/block/HotLiquidBlock`
- `cy/jdkdigital/productivemetalworks/common/block/IHeatingCoilBlock`
- `cy/jdkdigital/productivemetalworks/common/block/MeatBlock`

### block_entities
- `cy/jdkdigital/productivemetalworks/client/render/block/CastingBlockEntityRenderer`
- `cy/jdkdigital/productivemetalworks/client/render/block/FoundryCapacitorBlockEntityRenderer`
- `cy/jdkdigital/productivemetalworks/client/render/block/FoundryControllerBlockEntityRenderer`
- `cy/jdkdigital/productivemetalworks/client/render/block/FoundryTankBlockEntityRenderer`
- `cy/jdkdigital/productivemetalworks/client/render/block/FoundryTapBlockEntityRenderer`
- `cy/jdkdigital/productivemetalworks/common/block/entity/CastingBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryCapacitorBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryControllerBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryDrainBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryTankBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryTapBlockEntity`

### menus_screens
- `cy/jdkdigital/productivemetalworks/client/screen/FoundryControllerScreen`
- `cy/jdkdigital/productivemetalworks/common/menu/FoundryControllerContainer`

### entities
- `cy/jdkdigital/productivemetalworks/common/block/entity/CastingBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryCapacitorBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryControllerBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryDrainBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryTankBlockEntity`
- `cy/jdkdigital/productivemetalworks/common/block/entity/FoundryTapBlockEntity`

### config
- `cy/jdkdigital/productivemetalworks/Config`

### recipes
- `cy/jdkdigital/productivemetalworks/datagen/recipe/BlockCastingRecipeBuilder`
- `cy/jdkdigital/productivemetalworks/datagen/recipe/FluidAlloyingRecipeBuilder`
- `cy/jdkdigital/productivemetalworks/datagen/recipe/ItemCastingRecipeBuilder`
- `cy/jdkdigital/productivemetalworks/datagen/recipe/ItemMeltingRecipeBuilder`
- `cy/jdkdigital/productivemetalworks/recipe/BlockCastingRecipe`
- `cy/jdkdigital/productivemetalworks/recipe/EntityMeltingRecipe`
- `cy/jdkdigital/productivemetalworks/recipe/FluidAlloyingRecipe`
- `cy/jdkdigital/productivemetalworks/recipe/ICastingRecipe`
- `cy/jdkdigital/productivemetalworks/recipe/ItemCastingRecipe`
- `cy/jdkdigital/productivemetalworks/recipe/ItemMeltingRecipe`

### events
- `cy/jdkdigital/productivemetalworks/event/CastingRecipeEvent`
- `cy/jdkdigital/productivemetalworks/event/ClientEventHandler`
- `cy/jdkdigital/productivemetalworks/event/EventHandler`
- `cy/jdkdigital/productivemetalworks/event/ModEventHandler`
- `cy/jdkdigital/productivemetalworks/util/TickingSlotInventoryHandler`

### network
- `cy/jdkdigital/productivemetalworks/network/MoveFoundryFluidData`

### items

## Nested JarJar Modules

- `META-INF/jarjar/flywheel-neoforge-1.21.1-1.0.4-30.jar` — `flywheel` (548 classes, license: MIT)
- `META-INF/jarjar/ponder-neoforge-1.0.81+mc1.21.1.jar` — `ponder` (470 classes, license: MIT)
- `META-INF/jarjar/productivelib-1.21.1-0.2.0.jar` — `productivelib` (69 classes, license: All Rights Reserved)

