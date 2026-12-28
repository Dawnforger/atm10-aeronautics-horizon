# Dossier: Productive Trees (`productivetrees`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/productivetrees-1.21.1-1.1.1.jar`
- **SHA-512:** `6cbc5ca7bcc5a98568b0855253fb6d71adeb84622463425267d8bb576694bc62a30de988af54c048ec2d942de0899359b2580db11720f38f006106d9a60393a3`
- **Size:** 14,095,830 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.1.1
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** -
- **Dependencies:** productivebees, productivelib, treetap
- **Totals:** 187 classes, 3931 blockstates, 3483 item models, 4149 en_us lang keys

## Description

Trees for Bees

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 373
- **`data/diet/`**: `tags`: 3
- **`data/minecraft/`**: `tags`: 36
- **`data/neoforge/`**: `data_maps`: 1, `loot_modifiers`: 1
- **`data/productivebees/`**: `tags`: 4, `productivebees`: 1
- **`data/productivetrees/`**: `loot_table`: 3763, `recipe`: 3504, `advancement`: 2843, `worldgen`: 409, `tags`: 331, `structure`: 14, `loot_modifiers`: 6, `farmingforblockheads_compat`: 1, `patchouli_books`: 1, `trees.json`: 1
- **`data/sereneseasons/`**: `tags`: 4

## Asset Inventory (`assets/`)

- **`assets/emi/`**: `recipe`: 1
- **`assets/productivetrees/`**: `models`: 10824, `blockstates`: 3931, `textures`: 3481, `patchouli_books`: 13, `lang`: 3, `particles`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 2216
- `minecraft:crafting_shapeless`: 581
- `productivetrees:sawmill`: 173
- `botanypots:crop`: 163
- `mekanism:sawing`: 163
- `productivetrees:tree_pollination`: 148
- `minecraft:smelting`: 28
- `minecraft:smoking`: 26
- `treetap:tap_extract`: 5
- `productivebees:bee_conversion`: 1

## Top Java Packages

- `cy.jdkdigital.productivetrees.datagen` (25 classes)
- `cy.jdkdigital.productivetrees.common.block` (23 classes)
- `cy.jdkdigital.productivetrees.registry` (20 classes)
- `cy.jdkdigital.productivetrees.feature.trunkplacers` (17 classes)
- `cy.jdkdigital.productivetrees.common.block.entity` (14 classes)
- `cy.jdkdigital.productivetrees.feature.foliageplacers` (12 classes)
- `cy.jdkdigital.productivetrees.common.feature` (11 classes)
- `cy.jdkdigital.productivetrees.recipe` (7 classes)
- `cy.jdkdigital.productivetrees.inventory` (6 classes)
- `cy.jdkdigital.productivetrees.datagen.compat` (5 classes)
- `cy.jdkdigital.productivetrees.integrations.emi` (5 classes)
- `cy.jdkdigital.productivetrees.integrations.jei` (5 classes)
- `cy.jdkdigital.productivetrees.util` (5 classes)
- `cy.jdkdigital.productivetrees` (4 classes)
- `cy.jdkdigital.productivetrees.datagen.recipe` (4 classes)
- `cy.jdkdigital.productivetrees.inventory.screen` (4 classes)
- `cy.jdkdigital.productivetrees.client.particle` (3 classes)
- `cy.jdkdigital.productivetrees.client.render.block` (3 classes)
- `cy.jdkdigital.productivetrees.common.fluid` (3 classes)
- `cy.jdkdigital.productivetrees.common.fluid.type` (2 classes)

## Key Java Classes (Sample)

### blocks
- `cy/jdkdigital/productivetrees/client/render/block/PollinatedLeavesBlockEntityRenderer`
- `cy/jdkdigital/productivetrees/client/render/block/StripperBlockEntityRenderer`
- `cy/jdkdigital/productivetrees/client/render/block/TimeTravellerDisplayBlockEntityRenderer`
- `cy/jdkdigital/productivetrees/common/block/CoconutSproutBlock`
- `cy/jdkdigital/productivetrees/common/block/entity/EntitySpawnerBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/PollenSifterBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/PollinatedLeavesBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/ProductiveHangingSignBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/ProductiveSignBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/SawmillBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/StripperBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/TimeTravellerDisplayBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/WoodWorkerBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/EntitySpawner`
- `cy/jdkdigital/productivetrees/common/block/PollenSifter`
- `cy/jdkdigital/productivetrees/common/block/PollinatedLeaves`
- `cy/jdkdigital/productivetrees/common/block/ProductiveBranchLeavesBlock`
- `cy/jdkdigital/productivetrees/common/block/ProductiveCeilingHangingSignBlock`
- `cy/jdkdigital/productivetrees/common/block/ProductiveDanglerFruitBlock`
- `cy/jdkdigital/productivetrees/common/block/ProductiveDrippyFruitBlock`
- `cy/jdkdigital/productivetrees/common/block/ProductiveDroppyFruitBlock`
- `cy/jdkdigital/productivetrees/common/block/ProductiveFruitBlock`
- `cy/jdkdigital/productivetrees/common/block/ProductiveLeavesBlock`
- `cy/jdkdigital/productivetrees/common/block/ProductiveLogBlock`
- `cy/jdkdigital/productivetrees/common/block/ProductivePlankBlock`

### block_entities
- `cy/jdkdigital/productivetrees/client/render/block/PollinatedLeavesBlockEntityRenderer`
- `cy/jdkdigital/productivetrees/client/render/block/StripperBlockEntityRenderer`
- `cy/jdkdigital/productivetrees/client/render/block/TimeTravellerDisplayBlockEntityRenderer`
- `cy/jdkdigital/productivetrees/common/block/entity/EntitySpawnerBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/PollenSifterBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/PollinatedLeavesBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/ProductiveHangingSignBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/ProductiveSignBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/SawmillBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/StripperBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/TimeTravellerDisplayBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/WoodWorkerBlockEntity`

### entities
- `cy/jdkdigital/productivetrees/common/block/entity/EntitySpawnerBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/PollenSifterBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/PollinatedLeavesBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/ProductiveHangingSignBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/ProductiveSignBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/SawmillBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/StripperBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/TimeTravellerDisplayBlockEntity`
- `cy/jdkdigital/productivetrees/common/block/entity/WoodWorkerBlockEntity`

### config
- `cy/jdkdigital/productivetrees/common/feature/TemplateTreeConfiguration`
- `cy/jdkdigital/productivetrees/Config`
- `cy/jdkdigital/productivetrees/util/CropConfig`

### items
- `cy/jdkdigital/productivetrees/common/item/PollenItem`

### recipes
- `cy/jdkdigital/productivetrees/datagen/recipe/BotanyPotBlockDerivedCropRecipeBuilder`
- `cy/jdkdigital/productivetrees/datagen/recipe/SawmillRecipeBuilder`
- `cy/jdkdigital/productivetrees/datagen/recipe/TreePollinationRecipeBuilder`
- `cy/jdkdigital/productivetrees/datagen/recipe/TreetapRecipeBuilder`
- `cy/jdkdigital/productivetrees/recipe/LogStrippingRecipe`
- `cy/jdkdigital/productivetrees/recipe/RecipeHelper`
- `cy/jdkdigital/productivetrees/recipe/SawmillRecipe`
- `cy/jdkdigital/productivetrees/recipe/TreeFruitingRecipe`
- `cy/jdkdigital/productivetrees/recipe/TreePollinationRecipe`

### events
- `cy/jdkdigital/productivetrees/event/ClientEventHandler`
- `cy/jdkdigital/productivetrees/event/EventHandler`
- `cy/jdkdigital/productivetrees/integrations/productivebees/CompatHandler`

### menus_screens
- `cy/jdkdigital/productivetrees/inventory/screen/PollenSifterScreen`
- `cy/jdkdigital/productivetrees/inventory/screen/SawmillScreen`
- `cy/jdkdigital/productivetrees/inventory/screen/StripperScreen`
- `cy/jdkdigital/productivetrees/inventory/screen/WoodworkerScreen`

## Nested JarJar Modules

- `META-INF/jarjar/productivelib-1.21.1-0.2.0.jar` — `productivelib` (69 classes, license: All Rights Reserved)

