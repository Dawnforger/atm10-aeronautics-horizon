# Dossier: Productive Bees (`productivebees`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/productivebees-1.21.1-13.14.0.jar`
- **SHA-512:** `5fe344537e3c145dc422ed720027c2f3e70dfcbdf2e692f739a71af712c1339912b18851a291ad0ea81b54d5749138370d855c275027ee8ee31906b1158135f3`
- **Size:** 5,377,508 bytes
- **Loader:** neoforge | **Version:** 1.21.1-13.14.0
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** -
- **Dependencies:** geckolib, productivelib
- **Totals:** 524 classes, 237 blockstates, 332 item models, 1125 en_us lang keys

## Description

Useful bees

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 46
- **`data/create/`**: `tags`: 2
- **`data/curios/`**: `tags`: 1
- **`data/enderio/`**: `tags`: 1
- **`data/forcecraft/`**: `tags`: 1
- **`data/ftbchunks/`**: `tags`: 1
- **`data/gtceu/`**: `recipe`: 27
- **`data/iceandfire/`**: `recipe`: 3
- **`data/identity/`**: `tags`: 1
- **`data/industrialforegoingsouls/`**: `tags`: 1
- **`data/itemfilters/`**: `tags`: 1
- **`data/minecraft/`**: `tags`: 11
- **`data/mob_grinding_utils/`**: `tags`: 2
- **`data/modern_industrialization/`**: `recipe`: 3
- **`data/neoforge/`**: `data_maps`: 1, `loot_modifiers`: 1
- **`data/productivebees/`**: `recipe`: 1688, `productivebees`: 447, `advancement`: 263, `loot_table`: 232, `tags`: 204, `worldgen`: 52, `neoforge`: 26, `advancements`: 22, `loot_modifiers`: 9, `forbidden_arcanus`: 1, `patchouli_books`: 1
- **`data/the_bumblezone/`**: `bz_bee_queen_trades`: 1, `tags`: 1
- **`data/walkers/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/emi/`**: `recipe`: 1
- **`assets/productivebees/`**: `textures`: 1857, `models`: 1027, `patchouli_books`: 397, `blockstates`: 237, `geo`: 13, `lang`: 10, `particles`: 5, `animations`: 1

## Recipe Types

- `productivebees:advanced_beehive`: 447
- `productivebees:centrifuge`: 331
- `minecraft:crafting_shaped`: 172
- `minecraft:crafting_shapeless`: 146
- `productivebees:bee_conversion`: 136
- `productivebees:bee_breeding`: 109
- `minecraft:stonecutting`: 66
- `alchemistry:combiner`: 43
- `productivebees:bee_spawning`: 35
- `productivebees:block_conversion`: 29
- `alchemistry:dissolver`: 17
- `tconstruct:casting_table`: 14
- `tconstruct:melting`: 14
- `thermal:smelter`: 10
- `enderio:alloy_smelting`: 8
- `productivebees:item_conversion`: 8
- `gtceu:alloy_smelter`: 7
- `productivebees:bottler`: 7
- `productivebees:bee_nbt_changer`: 6
- `mysticalagriculture:infusion`: 6
- `gtceu:centrifuge`: 5
- `gtceu:electrolyzer`: 5
- `ae2:transform`: 5
- `ars_nouveau:enchanting_apparatus`: 5
- `productivebees:bee_fishing`: 5

## Top Java Packages

- `cy.jdkdigital.productivebees.datagen` (85 classes)
- `cy.jdkdigital.productivebees.common.block.entity` (45 classes)
- `cy.jdkdigital.productivebees.common.recipe` (35 classes)
- `cy.jdkdigital.productivebees.container` (33 classes)
- `cy.jdkdigital.productivebees.common.block` (31 classes)
- `cy.jdkdigital.productivebees.init` (29 classes)
- `cy.jdkdigital.productivebees.compat.jei` (21 classes)
- `cy.jdkdigital.productivebees.common.entity.bee` (18 classes)
- `cy.jdkdigital.productivebees.common.item` (15 classes)
- `cy.jdkdigital.productivebees.client.render.entity.model` (14 classes)
- `cy.jdkdigital.productivebees.compat.emi` (14 classes)
- `cy.jdkdigital.productivebees.gen.feature` (14 classes)
- `cy.jdkdigital.productivebees.util` (14 classes)
- `cy.jdkdigital.productivebees.common.entity.bee.hive` (13 classes)
- `cy.jdkdigital.productivebees.client.particle` (11 classes)
- `cy.jdkdigital.productivebees.common.entity.bee.solitary` (11 classes)
- `cy.jdkdigital.productivebees.container.gui` (10 classes)
- `cy.jdkdigital.productivebees.client.render.block` (9 classes)
- `cy.jdkdigital.productivebees.event` (9 classes)
- `cy.jdkdigital.productivebees.client.render.entity.layers` (8 classes)

## Key Java Classes (Sample)

### events
- `cy/jdkdigital/productivebees/capabilities/attributes/BeeAttributesHandler`
- `cy/jdkdigital/productivebees/compat/harvest/HarvestCompatHandler`
- `cy/jdkdigital/productivebees/compat/sussy/SussyCompatHandler`
- `cy/jdkdigital/productivebees/event/ClientModEventHandler`
- `cy/jdkdigital/productivebees/event/EventHandler`
- `cy/jdkdigital/productivebees/event/ModEventHandler`
- `cy/jdkdigital/productivebees/mixin/BeeMixin`
- `cy/jdkdigital/productivebees/mixin/BeePollinateGoalMixin`

### blocks
- `cy/jdkdigital/productivebees/client/render/block/AmberBlockEntityRenderer`
- `cy/jdkdigital/productivebees/client/render/block/BottlerBlockEntityRenderer`
- `cy/jdkdigital/productivebees/client/render/block/CentrifugeBlockEntityRenderer`
- `cy/jdkdigital/productivebees/client/render/block/FeederBlockEntityRenderer`
- `cy/jdkdigital/productivebees/client/render/block/JarBlockEntityRenderer`
- `cy/jdkdigital/productivebees/common/block/AdvancedBeehive`
- `cy/jdkdigital/productivebees/common/block/AdvancedBeehiveAbstract`
- `cy/jdkdigital/productivebees/common/block/Amber`
- `cy/jdkdigital/productivebees/common/block/BambooHive`
- `cy/jdkdigital/productivebees/common/block/Bottler`
- `cy/jdkdigital/productivebees/common/block/BreedingChamber`
- `cy/jdkdigital/productivebees/common/block/CanvasBeehive`
- `cy/jdkdigital/productivebees/common/block/CanvasExpansionBox`
- `cy/jdkdigital/productivebees/common/block/Catcher`
- `cy/jdkdigital/productivebees/common/block/Centrifuge`
- `cy/jdkdigital/productivebees/common/block/CombBlock`
- `cy/jdkdigital/productivebees/common/block/ConfigurableCombBlock`
- `cy/jdkdigital/productivebees/common/block/CryoStasis`
- `cy/jdkdigital/productivebees/common/block/DragonEggHive`
- `cy/jdkdigital/productivebees/common/block/entity/AdvancedBeehiveBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/AdvancedBeehiveBlockEntityAbstract`
- `cy/jdkdigital/productivebees/common/block/entity/AmberBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/BottlerBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/BreedingChamberBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/BumbleBeeNestBlockEntity`

### block_entities
- `cy/jdkdigital/productivebees/client/render/block/AmberBlockEntityRenderer`
- `cy/jdkdigital/productivebees/client/render/block/BottlerBlockEntityRenderer`
- `cy/jdkdigital/productivebees/client/render/block/CentrifugeBlockEntityRenderer`
- `cy/jdkdigital/productivebees/client/render/block/FeederBlockEntityRenderer`
- `cy/jdkdigital/productivebees/client/render/block/JarBlockEntityRenderer`
- `cy/jdkdigital/productivebees/common/block/entity/AdvancedBeehiveBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/AdvancedBeehiveBlockEntityAbstract`
- `cy/jdkdigital/productivebees/common/block/entity/AmberBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/BottlerBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/BreedingChamberBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/BumbleBeeNestBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/CanvasBeehiveBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/CanvasBlockEntityInterface`
- `cy/jdkdigital/productivebees/common/block/entity/CanvasExpansionBoxBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/CatcherBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/CentrifugeBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/CombBlockBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/CryoStasisBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/DragonEggHiveBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/ExpansionBoxBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/FeederBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/GeneIndexerBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/HeatedCentrifugeBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/HoneyGeneratorBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/IncubatorBlockEntity`

### entities
- `cy/jdkdigital/productivebees/client/render/entity/DyeBeeRenderer`
- `cy/jdkdigital/productivebees/client/render/entity/HoarderBeeRenderer`
- `cy/jdkdigital/productivebees/client/render/entity/layers/BeeBodyLayer`
- `cy/jdkdigital/productivebees/client/render/entity/model/HoarderBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/model/MediumBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/model/MediumCrystalBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/model/MediumElvisBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/model/MediumFoliageBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/model/MediumShellBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/model/PartialBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/model/ProductiveBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/model/RancherBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/model/SlimBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/model/SlimyBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/model/SmallBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/model/ThiccBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/model/TinyBeeModel`
- `cy/jdkdigital/productivebees/client/render/entity/ProductiveBeeRenderer`
- `cy/jdkdigital/productivebees/client/render/entity/RancherBeeRenderer`
- `cy/jdkdigital/productivebees/common/block/entity/AdvancedBeehiveBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/AdvancedBeehiveBlockEntityAbstract`
- `cy/jdkdigital/productivebees/common/block/entity/AmberBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/BottlerBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/BreedingChamberBlockEntity`
- `cy/jdkdigital/productivebees/common/block/entity/BumbleBeeNestBlockEntity`

### items
- `cy/jdkdigital/productivebees/client/render/item/JarBlockItemRenderer`
- `cy/jdkdigital/productivebees/common/item/AmberItem`
- `cy/jdkdigital/productivebees/common/item/BeeBomb`
- `cy/jdkdigital/productivebees/common/item/BeeCage`
- `cy/jdkdigital/productivebees/common/item/BeeNestHelmet`
- `cy/jdkdigital/productivebees/common/item/CombBlockItem`
- `cy/jdkdigital/productivebees/common/item/Gene`
- `cy/jdkdigital/productivebees/common/item/GeneBottle`
- `cy/jdkdigital/productivebees/common/item/Honeycomb`
- `cy/jdkdigital/productivebees/common/item/HoneyGeneratorItem`
- `cy/jdkdigital/productivebees/common/item/HoneyTreat`
- `cy/jdkdigital/productivebees/common/item/NestLocator`
- `cy/jdkdigital/productivebees/common/item/SpawnEgg`
- `cy/jdkdigital/productivebees/common/item/SturdyBeeCage`
- `cy/jdkdigital/productivebees/common/item/TreatOnAStick`
- `cy/jdkdigital/productivebees/init/ModItems`

### config
- `cy/jdkdigital/productivebees/common/block/ConfigurableCombBlock`
- `cy/jdkdigital/productivebees/common/entity/bee/ConfigurableBee`
- `cy/jdkdigital/productivebees/common/recipe/ConfigurableCombBlockRecipe`
- `cy/jdkdigital/productivebees/common/recipe/ConfigurableHoneycombRecipe`
- `cy/jdkdigital/productivebees/gen/feature/DecoratedHugeFungusConfiguration`
- `cy/jdkdigital/productivebees/init/ModConfiguredFeatures`
- `cy/jdkdigital/productivebees/ProductiveBeesConfig`

### recipes
- `cy/jdkdigital/productivebees/common/recipe/AdvancedBeehiveRecipe`
- `cy/jdkdigital/productivebees/common/recipe/BeeBombBeeCageRecipe`
- `cy/jdkdigital/productivebees/common/recipe/BeeBreedingRecipe`
- `cy/jdkdigital/productivebees/common/recipe/BeeConversionRecipe`
- `cy/jdkdigital/productivebees/common/recipe/BeeFishingRecipe`
- `cy/jdkdigital/productivebees/common/recipe/BeeFloweringRecipe`
- `cy/jdkdigital/productivebees/common/recipe/BeeNBTChangerRecipe`
- `cy/jdkdigital/productivebees/common/recipe/BeeSpawningRecipe`
- `cy/jdkdigital/productivebees/common/recipe/BlockConversionRecipe`
- `cy/jdkdigital/productivebees/common/recipe/BottlerRecipe`
- `cy/jdkdigital/productivebees/common/recipe/CentrifugeRecipe`
- `cy/jdkdigital/productivebees/common/recipe/CombineGeneRecipe`
- `cy/jdkdigital/productivebees/common/recipe/ConfigurableCombBlockRecipe`
- `cy/jdkdigital/productivebees/common/recipe/ConfigurableHoneycombRecipe`
- `cy/jdkdigital/productivebees/common/recipe/HoneyTreatGeneRecipe`
- `cy/jdkdigital/productivebees/common/recipe/IncubationRecipe`
- `cy/jdkdigital/productivebees/common/recipe/ItemConversionRecipe`
- `cy/jdkdigital/productivebees/common/recipe/TimedRecipeInterface`
- `cy/jdkdigital/productivebees/datagen/recipe/builder/AbstractRecipeBuilder`
- `cy/jdkdigital/productivebees/datagen/recipe/builder/BeeProduceRecipeBuilder`
- `cy/jdkdigital/productivebees/datagen/recipe/builder/CentrifugeRecipeBuilder`
- `cy/jdkdigital/productivebees/datagen/recipe/provider/RecipeProvider`

### menus_screens
- `cy/jdkdigital/productivebees/container/AdvancedBeehiveContainer`
- `cy/jdkdigital/productivebees/container/BottlerContainer`
- `cy/jdkdigital/productivebees/container/BreedingChamberContainer`
- `cy/jdkdigital/productivebees/container/CatcherContainer`
- `cy/jdkdigital/productivebees/container/CentrifugeContainer`
- `cy/jdkdigital/productivebees/container/CryoStasisContainer`
- `cy/jdkdigital/productivebees/container/FeederContainer`
- `cy/jdkdigital/productivebees/container/GeneIndexerContainer`
- `cy/jdkdigital/productivebees/container/gui/AdvancedBeehiveScreen`
- `cy/jdkdigital/productivebees/container/gui/BottlerScreen`
- `cy/jdkdigital/productivebees/container/gui/BreedingChamberScreen`
- `cy/jdkdigital/productivebees/container/gui/CatcherScreen`
- `cy/jdkdigital/productivebees/container/gui/CentrifugeScreen`
- `cy/jdkdigital/productivebees/container/gui/CryoStasisScreen`
- `cy/jdkdigital/productivebees/container/gui/FeederScreen`
- `cy/jdkdigital/productivebees/container/gui/GeneIndexerScreen`
- `cy/jdkdigital/productivebees/container/gui/HoneyGeneratorScreen`
- `cy/jdkdigital/productivebees/container/gui/IncubatorScreen`
- `cy/jdkdigital/productivebees/container/HeatedCentrifugeContainer`
- `cy/jdkdigital/productivebees/container/HoneyGeneratorContainer`
- `cy/jdkdigital/productivebees/container/IncubatorContainer`
- `cy/jdkdigital/productivebees/container/PoweredCentrifugeContainer`

### network
- `cy/jdkdigital/productivebees/network/packets/BeeDataMessage`

## Nested JarJar Modules

- `META-INF/jarjar/productivelib-1.21.1-0.2.0.jar` — `productivelib` (69 classes, license: All Rights Reserved)

