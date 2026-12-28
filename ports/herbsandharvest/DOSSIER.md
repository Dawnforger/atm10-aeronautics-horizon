# Dossier: Mama's Herbs and Harvest (`herbsandharvest`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/herbsandharvest-1.21.1-24.jar`
- **SHA-512:** `b2e404800392f8ddbffe3ee47053ef5cd8c8feb6e23581317acffdc683122955ee08e3f304587fdb2b3e403ebc7f30a005cab16a03cd72673c9b341e76eb79ef`
- **Size:** 17,821,603 bytes
- **Loader:** neoforge | **Version:** 1.21.1-24
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** ?
- **URL:** -
- **Dependencies:** none
- **Totals:** 207 classes, 151 blockstates, 389 item models, 879 en_us lang keys

## Description

Mama's Herbs and Harvest is a farming and food mod that adds crops, food-crafting related block, items, and foods to the game.

For mod content info, how-tos, recipes, and more, visit: https://mamailes.com/herbs/herbs.html 

 Pantry Update info: https://mamailes.com/herbs/pantry.html 

 Cheesemaking How-tos: https://mamailes.com/herbs/cheese.html

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/botanypots/`**: `recipe`: 47
- **`data/c/`**: `tags`: 161
- **`data/farmersdelight/`**: `recipe`: 53
- **`data/herbsandharvest/`**: `loot_modifiers`: 2438, `advancement`: 197, `recipe`: 196, `loot_table`: 124, `worldgen`: 20, `neoforge`: 10, `tags`: 6, `structure`: 5
- **`data/minecraft/`**: `tags`: 7
- **`data/neoforge/`**: `data_maps`: 1, `loot_modifiers`: 1

## Asset Inventory (`assets/`)

- **`assets/herbsandharvest/`**: `models`: 1605, `textures`: 998, `blockstates`: 151, `books`: 16, `particles`: 2, `sounds.json`: 1, `lang`: 1, `sounds`: 1

## Recipe Types

- `minecraft:crafting_shapeless`: 164
- `farmersdelight:cutting`: 53
- `botanypots:block_derived_crop`: 47
- `minecraft:crafting_shaped`: 17
- `minecraft:smelting`: 15

## Top Java Packages

- `com.mamailes.herbsandharvest.item` (21 classes)
- `com.mamailes.herbsandharvest.block.food.meals` (20 classes)
- `com.mamailes.herbsandharvest.init` (18 classes)
- `com.mamailes.herbsandharvest.util` (18 classes)
- `com.mamailes.herbsandharvest.block.food` (13 classes)
- `com.mamailes.herbsandharvest.block.entity` (11 classes)
- `com.mamailes.herbsandharvest.book.client` (9 classes)
- `com.mamailes.herbsandharvest.block.dessert` (8 classes)
- `com.mamailes.herbsandharvest.block.pantry` (8 classes)
- `com.mamailes.herbsandharvest.client.menu` (8 classes)
- `com.mamailes.herbsandharvest.block.entity.client.render` (7 classes)
- `com.mamailes.herbsandharvest.book` (6 classes)
- `com.mamailes.herbsandharvest` (5 classes)
- `com.mamailes.herbsandharvest.block.crop.grapes` (4 classes)
- `com.mamailes.herbsandharvest.particle` (4 classes)
- `com.mamailes.herbsandharvest.block.drinks.pitcher` (3 classes)
- `com.mamailes.herbsandharvest.client.screen` (3 classes)
- `com.mamailes.herbsandharvest.data.assets` (3 classes)
- `com.mamailes.herbsandharvest.data.other` (3 classes)
- `com.mamailes.herbsandharvest.item.plate` (3 classes)

## Key Java Classes (Sample)

### config
- `com/mamailes/herbsandharvest/Config`
- `com/mamailes/herbsandharvest/init/MHHConfiguredFeatures`
- `com/mamailes/herbsandharvest/init/MHHTreeConfigurations`

### events
- `com/mamailes/herbsandharvest/event/MHHCauldronInteractions`
- `com/mamailes/herbsandharvest/event/ModEventBusEvents`

### blocks
- `com/mamailes/herbsandharvest/block/MHHSaplingBlock`
- `com/mamailes/herbsandharvest/block/basin/SaltBasinBlock`
- `com/mamailes/herbsandharvest/block/basket/CropBasketBlock`
- `com/mamailes/herbsandharvest/block/cheese/CheeseWheelBlock`
- `com/mamailes/herbsandharvest/block/crop/DoubleTallCropBlock`
- `com/mamailes/herbsandharvest/block/crop/DoubleTallCropTopBlock`
- `com/mamailes/herbsandharvest/block/crop/grapes/GrapeVines`
- `com/mamailes/herbsandharvest/block/crop/grapes/GrapeVinesBlock`
- `com/mamailes/herbsandharvest/block/crop/grapes/GrapeVinesPlantBlock`
- `com/mamailes/herbsandharvest/block/crop/grapes/HHCropBlock`
- `com/mamailes/herbsandharvest/block/dessert/CheesecakeBlock`
- `com/mamailes/herbsandharvest/block/dessert/EdibleCakeBlock`
- `com/mamailes/herbsandharvest/block/dessert/EdiblePieBlock`
- `com/mamailes/herbsandharvest/block/dessert/PineappleCakeBlock`
- `com/mamailes/herbsandharvest/block/dessert/PlumPuddingBlock`
- `com/mamailes/herbsandharvest/block/drinks/cup/CupBlock`
- `com/mamailes/herbsandharvest/block/drinks/pitcher/PitcherBlock`
- `com/mamailes/herbsandharvest/block/entity/CheeseCauldronBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/CheeseShelfBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/ChurnBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/CropBasketBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/DinnerPlateBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/JarBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/SpiceJarBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/client/render/ChurnBlockEntityRenderer`

### block_entities
- `com/mamailes/herbsandharvest/block/entity/CheeseCauldronBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/CheeseShelfBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/ChurnBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/CropBasketBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/DinnerPlateBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/JarBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/SpiceJarBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/client/render/ChurnBlockEntityRenderer`
- `com/mamailes/herbsandharvest/block/entity/client/render/CropBasketBlockEntityRenderer`
- `com/mamailes/herbsandharvest/block/entity/client/render/JarBlockEntityRenderer`

### entities
- `com/mamailes/herbsandharvest/block/entity/CheeseCauldronBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/CheeseShelfBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/ChurnBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/CropBasketBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/DinnerPlateBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/JarBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/SpiceJarBlockEntity`
- `com/mamailes/herbsandharvest/block/entity/client/render/ChurnBlockEntityRenderer`
- `com/mamailes/herbsandharvest/block/entity/client/render/CropBasketBlockEntityRenderer`
- `com/mamailes/herbsandharvest/block/entity/client/render/DinnerPlateBER`
- `com/mamailes/herbsandharvest/block/entity/client/render/JarBlockEntityRenderer`
- `com/mamailes/herbsandharvest/block/entity/client/render/SpiceJarRenderer`

### menus_screens
- `com/mamailes/herbsandharvest/client/menu/CheeseShelfMenu`
- `com/mamailes/herbsandharvest/client/menu/JarMenu`
- `com/mamailes/herbsandharvest/client/menu/SpiceJarMenu`
- `com/mamailes/herbsandharvest/client/screen/CheeseShelfScreen`
- `com/mamailes/herbsandharvest/client/screen/JarScreen`
- `com/mamailes/herbsandharvest/client/screen/SpiceJarScreen`

### items
- `com/mamailes/herbsandharvest/init/MHHItems`
- `com/mamailes/herbsandharvest/item/CakeBlockItem`
- `com/mamailes/herbsandharvest/item/CheeseItem`
- `com/mamailes/herbsandharvest/item/CheeseWheelBlockItem`
- `com/mamailes/herbsandharvest/item/CheesecakeBlockItem`
- `com/mamailes/herbsandharvest/item/CookedFoodItem`
- `com/mamailes/herbsandharvest/item/CreamBucketItem`
- `com/mamailes/herbsandharvest/item/CropItem`
- `com/mamailes/herbsandharvest/item/CropSeedItem`
- `com/mamailes/herbsandharvest/item/CupBlockItem`
- `com/mamailes/herbsandharvest/item/DessertItem`
- `com/mamailes/herbsandharvest/item/DinnerPlateBlockItem`
- `com/mamailes/herbsandharvest/item/HHGuideBookItem`
- `com/mamailes/herbsandharvest/item/MilkItem`
- `com/mamailes/herbsandharvest/item/PieBlockItem`
- `com/mamailes/herbsandharvest/item/PitcherBlockItem`
- `com/mamailes/herbsandharvest/item/PitcherItem`
- `com/mamailes/herbsandharvest/item/PlaceableHerbItem`
- `com/mamailes/herbsandharvest/item/PotFoodBlockItem`
- `com/mamailes/herbsandharvest/item/RawCheeseItem`
- `com/mamailes/herbsandharvest/item/SpiceJarItem`
- `com/mamailes/herbsandharvest/item/bowl/BowlFoodItem`
- `com/mamailes/herbsandharvest/item/condiment/CondimentItem`
- `com/mamailes/herbsandharvest/item/plate/DelftwareServedPlateBlockItem`
- `com/mamailes/herbsandharvest/item/plate/HolidayServedPlateBlockItem`

