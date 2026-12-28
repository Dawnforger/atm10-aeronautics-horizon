# Dossier: Excessive Utilities (`excessive_utilities`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/excessive-utilities-1.21.1-1.11.0-build.69.jar`
- **SHA-512:** `4f3811588428c536cbec8c8f2e1afb0cf9ad8a67073aad983ee447e49dd3b3eedadd6a3564d4044f41acd50812942da28cb1139c639fa64a24fbbf2e84259673`
- **Size:** 17,600,432 bytes
- **Loader:** neoforge | **Version:** 1.11.0
- **License:** Unknown → **Policy:** `ARR_USE_JAR`
- **Authors:** aaronhowser1
- **URL:** -
- **Dependencies:** aaron, curios, kotlinforforge
- **Totals:** 1175 classes, 465 blockstates, 562 item models, 920 en_us lang keys

## Description

A modern remake of Extra Utilities 1 and 2!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 46
- **`data/curios/`**: `tags`: 2
- **`data/excessive_utilities/`**: `advancement`: 738, `recipe`: 719, `loot_table`: 475, `tags`: 59, `worldgen`: 37, `loot_modifiers`: 9, `enchantment`: 5, `neoforge`: 5, `dimension`: 3, `data_maps`: 3, `damage_type`: 2, `dimension_type`: 2, `curios`: 2, `structure`: 2
- **`data/minecraft/`**: `tags`: 34
- **`data/neoforge/`**: `loot_modifiers`: 1

## Asset Inventory (`assets/`)

- **`assets/excessive_utilities/`**: `models`: 1121, `textures`: 972, `blockstates`: 465, `lang`: 3, `particles`: 1
- **`assets/oracle_index/`**: `books`: 1419

## Recipe Types

- `minecraft:crafting_shaped`: 246
- `excessive_utilities:keep_paintbrush`: 208
- `minecraft:crafting_shapeless`: 128
- `excessive_utilities:crusher`: 47
- `excessive_utilities:shaped_unstable`: 34
- `excessive_utilities:single_item_fuel`: 22
- `excessive_utilities:resonator`: 8
- `excessive_utilities:qed`: 8
- `excessive_utilities:enchanter`: 6
- `excessive_utilities:world_interaction_item`: 3
- `excessive_utilities:shaped_division`: 2
- `excessive_utilities:item_and_fluid_fuel`: 2
- `minecraft:smelting`: 1
- `excessive_utilities:snow_globe`: 1
- `excessive_utilities:world_interaction_fluid`: 1
- `excessive_utilities:damage_glass_cutter`: 1
- `excessive_utilities:magmatic_fuel`: 1

## Top Java Packages

- `dev.aaronhowser.mods.excessive_utilities.registry` (138 classes)
- `dev.aaronhowser.mods.excessive_utilities.block` (126 classes)
- `dev.aaronhowser.mods.excessive_utilities.block_entity` (98 classes)
- `dev.aaronhowser.mods.excessive_utilities.item` (88 classes)
- `dev.aaronhowser.mods.excessive_utilities.recipe.machine` (85 classes)
- `dev.aaronhowser.mods.excessive_utilities.recipe.crafting` (45 classes)
- `dev.aaronhowser.mods.excessive_utilities.recipe.machine.generator_fuel` (43 classes)
- `dev.aaronhowser.mods.excessive_utilities.item.component` (38 classes)
- `dev.aaronhowser.mods.excessive_utilities.event` (34 classes)
- `dev.aaronhowser.mods.excessive_utilities.block_entity.base` (25 classes)
- `dev.aaronhowser.mods.excessive_utilities.compatibility.jei.category.generator_fuel` (20 classes)
- `dev.aaronhowser.mods.excessive_utilities.block_entity.generator` (19 classes)
- `dev.aaronhowser.mods.excessive_utilities.datagen.model` (17 classes)
- `dev.aaronhowser.mods.excessive_utilities.block_entity.base.generator` (16 classes)
- `dev.aaronhowser.mods.excessive_utilities.handler.grid_power` (15 classes)
- `dev.aaronhowser.mods.excessive_utilities.datagen.tag` (14 classes)
- `dev.aaronhowser.mods.excessive_utilities.datamap` (13 classes)
- `dev.aaronhowser.mods.excessive_utilities.datagen.datapack.worldgen` (12 classes)
- `dev.aaronhowser.mods.excessive_utilities.datagen.language` (11 classes)
- `dev.aaronhowser.mods.excessive_utilities.client.render.block_entity` (11 classes)

## Key Java Classes (Sample)

### events
- `dev/aaronhowser/mods/excessive_utilities/mixin/LevelMixin`
- `dev/aaronhowser/mods/excessive_utilities/mixin/AbstractFurnaceBlockEntityMixin`
- `dev/aaronhowser/mods/excessive_utilities/mixin/DiggingMixin`
- `dev/aaronhowser/mods/excessive_utilities/mixin/AnvilScreenMixin`
- `dev/aaronhowser/mods/excessive_utilities/mixin/EntityMixin`
- `dev/aaronhowser/mods/excessive_utilities/mixin/AnvilMenuMixin`
- `dev/aaronhowser/mods/excessive_utilities/mixin/LivingEntityRendererMixin`
- `dev/aaronhowser/mods/excessive_utilities/event/CommonEvents`
- `dev/aaronhowser/mods/excessive_utilities/event/ClientEvents`
- `dev/aaronhowser/mods/excessive_utilities/handler/LastMillenniumHandler`
- `dev/aaronhowser/mods/excessive_utilities/handler/rainbow_generator/PlayerGeneratorNetwork`
- `dev/aaronhowser/mods/excessive_utilities/handler/rainbow_generator/RainbowGeneratorHandler`
- `dev/aaronhowser/mods/excessive_utilities/handler/DepthsHandler`
- `dev/aaronhowser/mods/excessive_utilities/handler/bag_of_holding/BagOfHoldingHandler`
- `dev/aaronhowser/mods/excessive_utilities/handler/bag_of_holding/BagOfHolding`
- `dev/aaronhowser/mods/excessive_utilities/handler/grid_power/GridPowerHandler`
- `dev/aaronhowser/mods/excessive_utilities/handler/grid_power/PlayerGrid`
- `dev/aaronhowser/mods/excessive_utilities/handler/grid_power/GridGroup`
- `dev/aaronhowser/mods/excessive_utilities/handler/grid_power/GridPowerSnapshot`
- `dev/aaronhowser/mods/excessive_utilities/handler/grid_power/ClientGridPower`
- `dev/aaronhowser/mods/excessive_utilities/handler/grid_power/GridGroupManager`
- `dev/aaronhowser/mods/excessive_utilities/handler/grid_power/GridGroupResult`
- `dev/aaronhowser/mods/excessive_utilities/handler/grid_power/PlayerGridTracker`
- `dev/aaronhowser/mods/excessive_utilities/handler/grid_power/HeldRingGridPowerConsumer`
- `dev/aaronhowser/mods/excessive_utilities/handler/grid_power/GridPowerContribution`

### block_entities
- `dev/aaronhowser/mods/excessive_utilities/mixin/AbstractFurnaceBlockEntityMixin`
- `dev/aaronhowser/mods/excessive_utilities/registry/ModBlockEntityTypes`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/MagicalSnowGlobeBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/base/MechanicalInteractorBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/base/GpSourceBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/base/GpDrainBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/base/generator/GeneratorBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/base/SimpleMachineBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/base/TransferNodeBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/EnergyTrashCanBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/MechanicalUserBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/MiniChestBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/transfer_node/ItemTransferNodeBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/transfer_node/EnergyTransferNodeBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/transfer_node/FluidTransferNodeBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/MechanicalMinerBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/FluidTrashCanBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/QedBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/TrashCanBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/ender_porcupine/EnderPorcupineBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/CreativeHarvestBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/SlightlyLargerChestBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/CrusherBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/EnderQuarryBlockEntity`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/MagnumTorchBlockEntity`

### entities
- `dev/aaronhowser/mods/excessive_utilities/entity/FlatTransferNodeEntity`
- `dev/aaronhowser/mods/excessive_utilities/entity/MagicalBoomerangEntity`
- `dev/aaronhowser/mods/excessive_utilities/client/render/entity/MagicalBoomerangEntityRenderer`
- `dev/aaronhowser/mods/excessive_utilities/client/render/entity/FlatTransferNodeEntityRenderer`

### config
- `dev/aaronhowser/mods/excessive_utilities/config/ServerConfig`
- `dev/aaronhowser/mods/excessive_utilities/config/ClientConfig`
- `dev/aaronhowser/mods/excessive_utilities/datagen/language/ModConfigLang`
- `dev/aaronhowser/mods/excessive_utilities/datagen/datapack/worldgen/ModConfiguredFeatures`
- `dev/aaronhowser/mods/excessive_utilities/datagen/datapack/worldgen/ModConfiguredCarvers`
- `dev/aaronhowser/mods/excessive_utilities/packet/client_to_server/ConfigureEnderFrequencyPacket`
- `dev/aaronhowser/mods/excessive_utilities/block_entity/base/ConfigurableFluidTank`

### items
- `dev/aaronhowser/mods/excessive_utilities/registry/ModItems`
- `dev/aaronhowser/mods/excessive_utilities/item/DivisionSigilItem`
- `dev/aaronhowser/mods/excessive_utilities/item/tier/OpiniumTier`
- `dev/aaronhowser/mods/excessive_utilities/item/tier/UnstableTier`
- `dev/aaronhowser/mods/excessive_utilities/item/SickleItem`
- `dev/aaronhowser/mods/excessive_utilities/item/RedCoalItem`
- `dev/aaronhowser/mods/excessive_utilities/item/CompoundBowItem`
- `dev/aaronhowser/mods/excessive_utilities/item/AngelBlockItem`
- `dev/aaronhowser/mods/excessive_utilities/item/DropOfEvilItem`
- `dev/aaronhowser/mods/excessive_utilities/item/GlassCutterItem`
- `dev/aaronhowser/mods/excessive_utilities/item/DestructionPickaxeItem`
- `dev/aaronhowser/mods/excessive_utilities/item/ErosionShovelItem`
- `dev/aaronhowser/mods/excessive_utilities/item/BiomeMarkerItem`
- `dev/aaronhowser/mods/excessive_utilities/item/SoulFragmentItem`
- `dev/aaronhowser/mods/excessive_utilities/item/BuildersWandItem`
- `dev/aaronhowser/mods/excessive_utilities/item/PaintbrushItem`
- `dev/aaronhowser/mods/excessive_utilities/item/ReversingHoeItem`
- `dev/aaronhowser/mods/excessive_utilities/item/UnstableIngotItem`
- `dev/aaronhowser/mods/excessive_utilities/item/MagicalSnowGlobeBlockItem`
- `dev/aaronhowser/mods/excessive_utilities/item/HeatingCoilItem`
- `dev/aaronhowser/mods/excessive_utilities/item/PowerManagerItem`
- `dev/aaronhowser/mods/excessive_utilities/item/component/MagicalSnowGlobeProgressComponent`
- `dev/aaronhowser/mods/excessive_utilities/item/component/ItemFilterComponent`
- `dev/aaronhowser/mods/excessive_utilities/item/component/EnderFrequencyComponent`
- `dev/aaronhowser/mods/excessive_utilities/item/component/OpiniumCoreContentsComponent`

### blocks
- `dev/aaronhowser/mods/excessive_utilities/registry/ModBlocks`
- `dev/aaronhowser/mods/excessive_utilities/block/CreativeHarvestBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/SlightlyLargerChestBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/ResonatorBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/base/GpDrainBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/base/GpSourceBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/RedstoneClockBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/CreativeChestBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/EnderPorcupineBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/TransferNodeBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/SoundMufflerBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/RedstoneLanternBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/DepthsPortalBLock`
- `dev/aaronhowser/mods/excessive_utilities/block/EnderMarkerBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/EnderFluxCrystalBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/FireMillBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/MagicalWoodBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/CompressedBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/RedOrchidBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/GpPanelBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/TransferPipeBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/MechanicalInteractorBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/EUFurnaceBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/ResturbedMobSpawnerBlock`
- `dev/aaronhowser/mods/excessive_utilities/block/MoonStoneOreBlock`

### recipes
- `dev/aaronhowser/mods/excessive_utilities/datagen/recipe/ModRecipeProvider`
- `dev/aaronhowser/mods/excessive_utilities/datagen/recipe/builder/machine/ResonatorRecipeBuilder`
- `dev/aaronhowser/mods/excessive_utilities/datagen/recipe/builder/machine/QedRecipeBuilder`
- `dev/aaronhowser/mods/excessive_utilities/datagen/recipe/builder/machine/WorldInteractionFluidRecipeBuilder`
- `dev/aaronhowser/mods/excessive_utilities/datagen/recipe/builder/machine/EnchanterRecipeBuilder`
- `dev/aaronhowser/mods/excessive_utilities/datagen/recipe/builder/machine/WorldInteractionItemRecipeBuilder`
- `dev/aaronhowser/mods/excessive_utilities/datagen/recipe/builder/machine/CrusherRecipeBuilder`
- `dev/aaronhowser/mods/excessive_utilities/datagen/recipe/builder/machine/generator_fuel/ItemAndFluidFuelRecipeBuilder`
- `dev/aaronhowser/mods/excessive_utilities/datagen/recipe/builder/machine/generator_fuel/MagmaticFuelRecipeBuilder`
- `dev/aaronhowser/mods/excessive_utilities/datagen/recipe/builder/machine/generator_fuel/SingleItemFuelRecipeBuilder`
- `dev/aaronhowser/mods/excessive_utilities/datagen/recipe/builder/crafting/SpecialShapedRecipeBuilder`
- `dev/aaronhowser/mods/excessive_utilities/recipe/base/BlockStateIngredientKt`
- `dev/aaronhowser/mods/excessive_utilities/recipe/base/BlockStateIngredient`
- `dev/aaronhowser/mods/excessive_utilities/recipe/machine/ResonatorRecipe`
- `dev/aaronhowser/mods/excessive_utilities/recipe/machine/QedRecipe`
- `dev/aaronhowser/mods/excessive_utilities/recipe/machine/EnchanterRecipe`
- `dev/aaronhowser/mods/excessive_utilities/recipe/machine/WorldInteractionFluidRecipe`
- `dev/aaronhowser/mods/excessive_utilities/recipe/machine/WorldInteractionItemRecipe`
- `dev/aaronhowser/mods/excessive_utilities/recipe/machine/CrusherRecipe`
- `dev/aaronhowser/mods/excessive_utilities/recipe/machine/generator_fuel/ItemAndFluidFuelRecipe`
- `dev/aaronhowser/mods/excessive_utilities/recipe/machine/generator_fuel/GeneratorFuelRecipe`
- `dev/aaronhowser/mods/excessive_utilities/recipe/machine/generator_fuel/SingleItemFuelRecipe`
- `dev/aaronhowser/mods/excessive_utilities/recipe/machine/generator_fuel/MagmaticFuelRecipe`
- `dev/aaronhowser/mods/excessive_utilities/recipe/crafting/KeepPaintbrushRecipe`
- `dev/aaronhowser/mods/excessive_utilities/recipe/crafting/DamageGlassCutterRecipe`

### menus_screens
- `dev/aaronhowser/mods/excessive_utilities/menu/single_slot/SingleSlotScreen`
- `dev/aaronhowser/mods/excessive_utilities/menu/single_slot/SingleSlotMenu`
- `dev/aaronhowser/mods/excessive_utilities/menu/base/components/ProgressArrow`
- `dev/aaronhowser/mods/excessive_utilities/menu/base/components/FluidBar`
- `dev/aaronhowser/mods/excessive_utilities/menu/base/components/EnergyBar`
- `dev/aaronhowser/mods/excessive_utilities/menu/base/components/ToggleSpriteButton`
- `dev/aaronhowser/mods/excessive_utilities/menu/base/BaseMechanicalInteractorMenu`
- `dev/aaronhowser/mods/excessive_utilities/menu/base/TransferNodeUpgradeSlot`
- `dev/aaronhowser/mods/excessive_utilities/menu/resonator/ResonatorMenu`
- `dev/aaronhowser/mods/excessive_utilities/menu/resonator/ResonatorScreen`
- `dev/aaronhowser/mods/excessive_utilities/menu/fluid_filter_menu/FluidFilterMenu`
- `dev/aaronhowser/mods/excessive_utilities/menu/fluid_filter_menu/FluidFilterScreen`
- `dev/aaronhowser/mods/excessive_utilities/menu/single_item_generator/SingleItemGeneratorScreen`
- `dev/aaronhowser/mods/excessive_utilities/menu/single_item_generator/SingleItemGeneratorMenu`
- `dev/aaronhowser/mods/excessive_utilities/menu/bag_of_holding/BagOfHoldingMenu`
- `dev/aaronhowser/mods/excessive_utilities/menu/ender_porcupine/EnderPorcupineMenu`
- `dev/aaronhowser/mods/excessive_utilities/menu/ender_porcupine/EnderPorcupineScreen`
- `dev/aaronhowser/mods/excessive_utilities/menu/enchanter/EnchanterMenu`
- `dev/aaronhowser/mods/excessive_utilities/menu/enchanter/EnchanterScreen`
- `dev/aaronhowser/mods/excessive_utilities/menu/quantum_quarry/QuantumQuarryScreen`
- `dev/aaronhowser/mods/excessive_utilities/menu/quantum_quarry/QuantumQuarryMenu`
- `dev/aaronhowser/mods/excessive_utilities/menu/ender_frequency/EnderFrequencyScreen`
- `dev/aaronhowser/mods/excessive_utilities/menu/ender_frequency/EnderFrequencyMenu`
- `dev/aaronhowser/mods/excessive_utilities/menu/crusher/CrusherMenu`
- `dev/aaronhowser/mods/excessive_utilities/menu/crusher/CrusherScreen`

### network
- `dev/aaronhowser/mods/excessive_utilities/packet/client_to_server/ConfigureEnderFrequencyPacket`
- `dev/aaronhowser/mods/excessive_utilities/packet/client_to_server/UpdateControlsPacket`
- `dev/aaronhowser/mods/excessive_utilities/packet/server_to_client/UpdateGridPowerPacket`
- `dev/aaronhowser/mods/excessive_utilities/packet/server_to_client/TransferNodeParticlesPacket`
- `dev/aaronhowser/mods/excessive_utilities/packet/ModPacketHandler`

### commands
- `dev/aaronhowser/mods/excessive_utilities/command/GridPowerCommand`
- `dev/aaronhowser/mods/excessive_utilities/command/ModCommands`
- `dev/aaronhowser/mods/excessive_utilities/command/SetCursedCommand`

