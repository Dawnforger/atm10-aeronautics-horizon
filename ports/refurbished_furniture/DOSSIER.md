# Dossier: MrCrayfish's Furniture Mod: Refurbished (`refurbished_furniture`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/refurbished_furniture-neoforge-1.21.1-1.0.22.jar`
- **SHA-512:** `fde4f40a3a6439c43df1f522a92a1bd16e4a175966d17efe9dea425d42f7906e7ed7771fd84182b1fd7f3bb86ecd6b969fdca3c4aca4719597e4832e75ae2511`
- **Size:** 7,133,477 bytes
- **Loader:** neoforge | **Version:** 1.0.22
- **License:** MIT → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** MrCrayfish
- **URL:** https://mrcrayfish.com/mods/furniture_refurbished
- **Dependencies:** framework
- **Totals:** 575 classes, 449 blockstates, 475 item models, 654 en_us lang keys

## Description

The next generation of MrCrayfish's Furniture Mod, built from the ground up with brand-new blocks, models, original sounds, and gameplay mechanics. Experience the new yet familiar charm of the original mod, and furnish your house with the hundreds of new and original decorations and functional blocks. Jump into new gameplay mechanics with the introduction of the electricity system to power all your appliances and electronics.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 5
- **`data/carryon/`**: `tags`: 1
- **`data/farmersdelight/`**: `tags`: 1
- **`data/minecraft/`**: `tags`: 7
- **`data/refurbished_furniture/`**: `recipe`: 709, `advancement`: 702, `loot_table`: 449, `tags`: 29, `backpacked`: 1, `damage_type`: 1

## Asset Inventory (`assets/`)

- **`assets/refurbished_furniture/`**: `models`: 2631, `textures`: 561, `blockstates`: 449, `sounds`: 75, `particles`: 4, `lang`: 2, `atlases`: 1, `backpacked`: 1, `font`: 1, `sounds.json`: 1

## Recipe Types

- `refurbished_furniture:workbench_constructing`: 444
- `minecraft:crafting_shapeless`: 134
- `minecraft:crafting_shaped`: 70
- `refurbished_furniture:cutting_board_slicing`: 41
- `refurbished_furniture:cutting_board_combining`: 6
- `refurbished_furniture:oven_baking`: 4
- `refurbished_furniture:freezer_solidifying`: 3
- `refurbished_furniture:frying_pan_cooking`: 3
- `refurbished_furniture:toaster_heating`: 2
- `refurbished_furniture:crafting_special_door_mat_copy`: 1
- `refurbished_furniture:microwave_heating`: 1

## Top Java Packages

- `com.mrcrayfish.furniture.refurbished.block` (78 classes)
- `com.mrcrayfish.furniture.refurbished.blockentity` (62 classes)
- `com.mrcrayfish.furniture.refurbished.network.message` (33 classes)
- `com.mrcrayfish.furniture.refurbished.data` (29 classes)
- `com.mrcrayfish.furniture.refurbished.client` (27 classes)
- `com.mrcrayfish.furniture.refurbished.crafting` (27 classes)
- `com.mrcrayfish.furniture.refurbished.client.gui.screen` (25 classes)
- `com.mrcrayfish.furniture.refurbished.inventory` (25 classes)
- `com.mrcrayfish.furniture.refurbished` (18 classes)
- `com.mrcrayfish.furniture.refurbished.computer.client.graphics` (17 classes)
- `com.mrcrayfish.furniture.refurbished.core` (17 classes)
- `com.mrcrayfish.furniture.refurbished.computer.app` (16 classes)
- `com.mrcrayfish.furniture.refurbished.client.renderer.blockentity` (15 classes)
- `com.mrcrayfish.furniture.refurbished.platform` (15 classes)
- `com.mrcrayfish.furniture.refurbished.electricity` (13 classes)
- `com.mrcrayfish.furniture.refurbished.platform.services` (11 classes)
- `com.mrcrayfish.furniture.refurbished.client.particle` (10 classes)
- `com.mrcrayfish.furniture.refurbished.client.registration` (10 classes)
- `com.mrcrayfish.furniture.refurbished.compat.jei.categories` (10 classes)
- `com.mrcrayfish.furniture.refurbished.data.model` (10 classes)

## Key Java Classes (Sample)

### config
- `com/mrcrayfish/furniture/refurbished/Config`

### events
- `com/mrcrayfish/furniture/refurbished/NeoForgeEvents`
- `com/mrcrayfish/furniture/refurbished/client/LinkHandler`
- `com/mrcrayfish/furniture/refurbished/client/NeoForgeClientEvents`
- `com/mrcrayfish/furniture/refurbished/compat/crafttweaker/handlers/CuttingBoardCombiningRecipeHandler`
- `com/mrcrayfish/furniture/refurbished/compat/crafttweaker/handlers/CuttingBoardSlicingRecipeHandler`
- `com/mrcrayfish/furniture/refurbished/compat/crafttweaker/handlers/FreezerSolidifyingRecipeHandler`
- `com/mrcrayfish/furniture/refurbished/compat/crafttweaker/handlers/FryingPanCookingRecipeHandler`
- `com/mrcrayfish/furniture/refurbished/compat/crafttweaker/handlers/GrillCookingRecipeHandler`
- `com/mrcrayfish/furniture/refurbished/compat/crafttweaker/handlers/MicrowaveHeatingRecipeHandler`
- `com/mrcrayfish/furniture/refurbished/compat/crafttweaker/handlers/OvenBakingRecipeHandler`
- `com/mrcrayfish/furniture/refurbished/compat/crafttweaker/handlers/ToasterHeatingRecipeHandler`
- `com/mrcrayfish/furniture/refurbished/compat/crafttweaker/handlers/WorkbenchConstructingRecipeHandler`
- `com/mrcrayfish/furniture/refurbished/mixin/BlockEntityMixin`
- `com/mrcrayfish/furniture/refurbished/mixin/EntityAccessor`
- `com/mrcrayfish/furniture/refurbished/mixin/EntityMixin`
- `com/mrcrayfish/furniture/refurbished/mixin/LevelChunkMixin`
- `com/mrcrayfish/furniture/refurbished/mixin/LevelMixin`
- `com/mrcrayfish/furniture/refurbished/mixin/LivingEntityMixin`
- `com/mrcrayfish/furniture/refurbished/mixin/ServerLevelMixin`
- `com/mrcrayfish/furniture/refurbished/mixin/client/AbstractSelectionListMixin`
- `com/mrcrayfish/furniture/refurbished/mixin/client/ClientRecipeBookMixin`
- `com/mrcrayfish/furniture/refurbished/mixin/client/CreativeModeInventoryScreenMixin`
- `com/mrcrayfish/furniture/refurbished/mixin/client/ModelManagerMixin`
- `com/mrcrayfish/furniture/refurbished/mixin/client/ScreenAccessor`
- `com/mrcrayfish/furniture/refurbished/network/play/ClientPlayHandler`

### blocks
- `com/mrcrayfish/furniture/refurbished/block/BasinBlock`
- `com/mrcrayfish/furniture/refurbished/block/BathBlock`
- `com/mrcrayfish/furniture/refurbished/block/BlockProperties`
- `com/mrcrayfish/furniture/refurbished/block/CeilingFanBlock`
- `com/mrcrayfish/furniture/refurbished/block/CeilingLightBlock`
- `com/mrcrayfish/furniture/refurbished/block/ChairBlock`
- `com/mrcrayfish/furniture/refurbished/block/ColouredBasinBlock`
- `com/mrcrayfish/furniture/refurbished/block/ColouredBathBlock`
- `com/mrcrayfish/furniture/refurbished/block/ColouredKitchenCabinetryBlock`
- `com/mrcrayfish/furniture/refurbished/block/ColouredKitchenDrawerBlock`
- `com/mrcrayfish/furniture/refurbished/block/ColouredKitchenSinkBlock`
- `com/mrcrayfish/furniture/refurbished/block/ColouredKitchenStorageCabinetBlock`
- `com/mrcrayfish/furniture/refurbished/block/ColouredToiletBlock`
- `com/mrcrayfish/furniture/refurbished/block/ComputerBlock`
- `com/mrcrayfish/furniture/refurbished/block/CoolerBlock`
- `com/mrcrayfish/furniture/refurbished/block/CrateBlock`
- `com/mrcrayfish/furniture/refurbished/block/CuttingBoardBlock`
- `com/mrcrayfish/furniture/refurbished/block/DeskBlock`
- `com/mrcrayfish/furniture/refurbished/block/DoorMatBlock`
- `com/mrcrayfish/furniture/refurbished/block/DoorbellBlock`
- `com/mrcrayfish/furniture/refurbished/block/DrawerBlock`
- `com/mrcrayfish/furniture/refurbished/block/ElectricityGeneratorBlock`
- `com/mrcrayfish/furniture/refurbished/block/FreezerBlock`
- `com/mrcrayfish/furniture/refurbished/block/FridgeBlock`
- `com/mrcrayfish/furniture/refurbished/block/FryingPanBlock`

### block_entities
- `com/mrcrayfish/furniture/refurbished/blockentity/BasicContainerCounter`
- `com/mrcrayfish/furniture/refurbished/blockentity/BasicLootBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/BasinBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/BathBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/CeilingFanBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/ComputerBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/CoolerBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/CrateBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/CuttingBoardBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/DoorMatBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/DoorbellBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/DrawerBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/ElectricityGeneratorBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/ElectricityModuleBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/ElectricityModuleContainerBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/ElectricityModuleLootBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/ElectricityModuleProcessingLootBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/ElectricitySourceBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/ElectricitySourceContainerBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/ElectricitySourceLootBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/FlipAnimation`
- `com/mrcrayfish/furniture/refurbished/blockentity/FreezerBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/FridgeBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/FryingPanBlockEntity`
- `com/mrcrayfish/furniture/refurbished/blockentity/GrillBlockEntity`

### menus_screens
- `com/mrcrayfish/furniture/refurbished/client/gui/ClientWorkbenchRecipeIngredientTooltip`
- `com/mrcrayfish/furniture/refurbished/client/gui/ClientWorkbenchRecipeTooltip`
- `com/mrcrayfish/furniture/refurbished/client/gui/IOverrideGetEntry`
- `com/mrcrayfish/furniture/refurbished/client/gui/overlay/CuttingBoardHelperOverlay`
- `com/mrcrayfish/furniture/refurbished/client/gui/overlay/IHudOverlay`
- `com/mrcrayfish/furniture/refurbished/client/gui/overlay/NodeIndicatorOverlay`
- `com/mrcrayfish/furniture/refurbished/client/gui/recipe/FreezerRecipeBookComponent`
- `com/mrcrayfish/furniture/refurbished/client/gui/recipe/MicrowaveRecipeBookComponent`
- `com/mrcrayfish/furniture/refurbished/client/gui/recipe/OvenRecipeBookComponent`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/AbstractFreezerScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/AbstractMicrowaveScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/AbstractStoveScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/ComputerScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/DoorMatScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/ElectricityContainerScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/ElectricityGeneratorScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/FreezerScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/IWidgetGroup`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/MicrowaveScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/PostBoxScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/RecyclingBinScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/StoveScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/TextInputScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/screen/WorkbenchScreen`
- `com/mrcrayfish/furniture/refurbished/client/gui/toast/ItemToast`

### recipes
- `com/mrcrayfish/furniture/refurbished/client/gui/recipe/FreezerRecipeBookComponent`
- `com/mrcrayfish/furniture/refurbished/client/gui/recipe/MicrowaveRecipeBookComponent`
- `com/mrcrayfish/furniture/refurbished/client/gui/recipe/OvenRecipeBookComponent`

### entities
- `com/mrcrayfish/furniture/refurbished/client/renderer/entity/SeatRenderer`
- `com/mrcrayfish/furniture/refurbished/entity/Seat`

### items
- `com/mrcrayfish/furniture/refurbished/core/ModItems`
- `com/mrcrayfish/furniture/refurbished/item/FridgeItem`
- `com/mrcrayfish/furniture/refurbished/item/MailboxItem`
- `com/mrcrayfish/furniture/refurbished/item/PackageItem`
- `com/mrcrayfish/furniture/refurbished/item/PoweredItem`
- `com/mrcrayfish/furniture/refurbished/item/TelevisionRemoteItem`
- `com/mrcrayfish/furniture/refurbished/item/WrenchItem`

### network
- `com/mrcrayfish/furniture/refurbished/network/Network`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageClearMessage`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageComputerOpenProgram`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageComputerState`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageDeleteLink`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageDoorbellNotification`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageFlipAnimation`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageFlushItem`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageHomeControl`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageNameMailbox`
- `com/mrcrayfish/furniture/refurbished/network/message/MessagePaddleBall`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageSendPackage`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageSetName`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageShowDeliveryResult`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageSyncFluid`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageSyncLink`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageTelevisionChannel`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageTogglePower`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageToolAnimation`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageUpdatePainting`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageWaterTapAnimation`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageWithdrawExperience`
- `com/mrcrayfish/furniture/refurbished/network/message/MessageWorkbench`
- `com/mrcrayfish/furniture/refurbished/network/play/ClientPlayHandler`
- `com/mrcrayfish/furniture/refurbished/network/play/ServerPlayHandler`

