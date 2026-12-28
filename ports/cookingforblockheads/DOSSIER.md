# Dossier: Cooking for Blockheads (`cookingforblockheads`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/cookingforblockheads-neoforge-1.21.1-21.1.24.jar`
- **SHA-512:** `53ff42b011995b6eb434eaa2979db9a5bfce9b5722cde7706cca859925e019d3448b9385c5f7e522825293d50dbc20112f6017cb297d4d323d351dd07c7fe114`
- **Size:** 1,266,042 bytes
- **Loader:** neoforge | **Version:** 21.1.24
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** BlayTheNinth
- **URL:** https://mods.twelveiterations.com/minecraft/cookingforblockheads
- **Dependencies:** balm
- **Totals:** 229 classes, 140 blockstates, 148 item models, 260 en_us lang keys

## Description

Adds a cooking book and multiblock kitchens that only shows recipes you can make with what you currently have in your inventory.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/cookingforblockheads/`**: `recipe`: 156, `advancement`: 154, `loot_table`: 140, `tags`: 23
- **`data/create/`**: `tags`: 1
- **`data/inspirations/`**: `tags`: 1
- **`data/minecraft/`**: `tags`: 2

## Asset Inventory (`assets/`)

- **`assets/cookingforblockheads/`**: `models`: 681, `textures`: 202, `blockstates`: 140, `lang`: 15, `sounds`: 6, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shapeless`: 119
- `minecraft:crafting_shaped`: 33
- `minecraft:smelting`: 2
- `cookingforblockheads:toaster`: 2

## Top Java Packages

- `net.blay09.mods.cookingforblockheads.block.entity` (34 classes)
- `net.blay09.mods.cookingforblockheads.block` (25 classes)
- `net.blay09.mods.cookingforblockheads.menu` (21 classes)
- `net.blay09.mods.cookingforblockheads.compat` (19 classes)
- `net.blay09.mods.cookingforblockheads.api` (16 classes)
- `net.blay09.mods.cookingforblockheads.client.render` (13 classes)
- `net.blay09.mods.cookingforblockheads.network.message` (11 classes)
- `net.blay09.mods.cookingforblockheads.crafting` (10 classes)
- `net.blay09.mods.cookingforblockheads` (9 classes)
- `net.blay09.mods.cookingforblockheads.item` (8 classes)
- `net.blay09.mods.cookingforblockheads.kitchen` (7 classes)
- `net.blay09.mods.cookingforblockheads.recipe` (7 classes)
- `net.blay09.mods.cookingforblockheads.menu.slot` (7 classes)
- `net.blay09.mods.cookingforblockheads.client.gui.screen` (6 classes)
- `net.blay09.mods.cookingforblockheads.client` (5 classes)
- `net.blay09.mods.cookingforblockheads.compat.jei` (4 classes)
- `net.blay09.mods.cookingforblockheads.compat.json` (4 classes)
- `net.blay09.mods.cookingforblockheads.client.gui` (4 classes)
- `net.blay09.mods.cookingforblockheads.menu.comparator` (4 classes)
- `net.blay09.mods.cookingforblockheads.api.event` (3 classes)

## Key Java Classes (Sample)

### events
- `net/blay09/mods/cookingforblockheads/CowJarHandler`
- `net/blay09/mods/cookingforblockheads/api/KitchenRecipeHandler`
- `net/blay09/mods/cookingforblockheads/api/event/OvenItemSmeltedEvent`
- `net/blay09/mods/cookingforblockheads/api/event/OvenCookedEvent`
- `net/blay09/mods/cookingforblockheads/api/event/PopulateCookingRegistryEvent`
- `net/blay09/mods/cookingforblockheads/ItemHandlerKitchenItemProvider`
- `net/blay09/mods/cookingforblockheads/compat/KitchenCookingPotRecipeHandler`
- `net/blay09/mods/cookingforblockheads/crafting/KitchenSmeltingRecipeHandler`
- `net/blay09/mods/cookingforblockheads/crafting/KitchenShapedRecipeHandler`
- `net/blay09/mods/cookingforblockheads/crafting/KitchenShapelessRecipeHandler`
- `net/blay09/mods/cookingforblockheads/crafting/AbstractKitchenCraftingRecipeHandler`

### items
- `net/blay09/mods/cookingforblockheads/item/ItemIceUnit`
- `net/blay09/mods/cookingforblockheads/item/ModItems`
- `net/blay09/mods/cookingforblockheads/item/ItemRecipeBook`
- `net/blay09/mods/cookingforblockheads/item/ItemHeatingUnit`
- `net/blay09/mods/cookingforblockheads/item/ItemPreservationChamber`

### config
- `net/blay09/mods/cookingforblockheads/CookingForBlockheadsConfig`
- `net/blay09/mods/cookingforblockheads/CookingForBlockheadsConfigData`

### recipes
- `net/blay09/mods/cookingforblockheads/recipe/OvenRecipe`
- `net/blay09/mods/cookingforblockheads/recipe/ToasterRecipe`
- `net/blay09/mods/cookingforblockheads/recipe/ModRecipes`

### network
- `net/blay09/mods/cookingforblockheads/network/message/SyncedEffectMessage`
- `net/blay09/mods/cookingforblockheads/network/message/ToggleFavoriteMessage`
- `net/blay09/mods/cookingforblockheads/network/message/AvailableCraftablesListMessage`
- `net/blay09/mods/cookingforblockheads/network/message/RequestAvailableCraftablesMessage`
- `net/blay09/mods/cookingforblockheads/network/message/ClientboundOvenResultsPacket`
- `net/blay09/mods/cookingforblockheads/network/message/SelectionRecipesListMessage`
- `net/blay09/mods/cookingforblockheads/network/message/KitchenFeedbackMessage`
- `net/blay09/mods/cookingforblockheads/network/message/FavoriteListMessage`
- `net/blay09/mods/cookingforblockheads/network/message/CraftRecipeMessage`
- `net/blay09/mods/cookingforblockheads/network/message/RequestSelectionRecipesMessage`
- `net/blay09/mods/cookingforblockheads/network/ModNetworking`

### blocks
- `net/blay09/mods/cookingforblockheads/block/CookingTableBlock`
- `net/blay09/mods/cookingforblockheads/block/KitchenFloorBlock`
- `net/blay09/mods/cookingforblockheads/block/DyedConnectorBlock`
- `net/blay09/mods/cookingforblockheads/block/SinkBlock`
- `net/blay09/mods/cookingforblockheads/block/CounterBlock`
- `net/blay09/mods/cookingforblockheads/block/ToolRackBlock`
- `net/blay09/mods/cookingforblockheads/block/FruitBasketBlock`
- `net/blay09/mods/cookingforblockheads/block/CowJarBlock`
- `net/blay09/mods/cookingforblockheads/block/CabinetBlock`
- `net/blay09/mods/cookingforblockheads/block/FridgeBlock`
- `net/blay09/mods/cookingforblockheads/block/ModBlocks`
- `net/blay09/mods/cookingforblockheads/block/OvenBlock`
- `net/blay09/mods/cookingforblockheads/block/SpiceRackBlock`
- `net/blay09/mods/cookingforblockheads/block/entity/IMutableNameable`
- `net/blay09/mods/cookingforblockheads/block/entity/MilkJarBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/CookingTableBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/OvenBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/ModBlockEntities`
- `net/blay09/mods/cookingforblockheads/block/entity/CowJarBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/util/TransferableContainer`
- `net/blay09/mods/cookingforblockheads/block/entity/util/DoorAnimator`
- `net/blay09/mods/cookingforblockheads/block/entity/util/TransferableBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/ToasterBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/CabinetBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/FruitBasketBlockEntity`

### block_entities
- `net/blay09/mods/cookingforblockheads/block/entity/MilkJarBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/CookingTableBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/OvenBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/CowJarBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/util/TransferableBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/ToasterBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/CabinetBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/FruitBasketBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/FridgeBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/ToolRackBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/CuttingBoardBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/SpiceRackBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/SinkBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/CounterBlockEntity`

### entities
- `net/blay09/mods/cookingforblockheads/block/entity/IMutableNameable`
- `net/blay09/mods/cookingforblockheads/block/entity/MilkJarBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/CookingTableBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/OvenBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/ModBlockEntities`
- `net/blay09/mods/cookingforblockheads/block/entity/CowJarBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/util/TransferableContainer`
- `net/blay09/mods/cookingforblockheads/block/entity/util/DoorAnimator`
- `net/blay09/mods/cookingforblockheads/block/entity/util/TransferableBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/ToasterBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/CabinetBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/FruitBasketBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/FridgeBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/ToolRackBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/CuttingBoardBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/SpiceRackBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/SinkBlockEntity`
- `net/blay09/mods/cookingforblockheads/block/entity/CounterBlockEntity`

### menus_screens
- `net/blay09/mods/cookingforblockheads/client/gui/SortButton`
- `net/blay09/mods/cookingforblockheads/client/gui/SaturationSortButton`
- `net/blay09/mods/cookingforblockheads/client/gui/NameSortButton`
- `net/blay09/mods/cookingforblockheads/client/gui/HungerSortButton`
- `net/blay09/mods/cookingforblockheads/client/gui/screen/OvenScreen`
- `net/blay09/mods/cookingforblockheads/client/gui/screen/FridgeScreen`
- `net/blay09/mods/cookingforblockheads/client/gui/screen/CounterScreen`
- `net/blay09/mods/cookingforblockheads/client/gui/screen/KitchenScreen`
- `net/blay09/mods/cookingforblockheads/client/gui/screen/SpiceRackScreen`
- `net/blay09/mods/cookingforblockheads/client/gui/screen/FruitBasketScreen`
- `net/blay09/mods/cookingforblockheads/menu/OvenMenu`
- `net/blay09/mods/cookingforblockheads/menu/FruitBasketMenu`
- `net/blay09/mods/cookingforblockheads/menu/IContainerWithDoor`
- `net/blay09/mods/cookingforblockheads/menu/KitchenMenu`
- `net/blay09/mods/cookingforblockheads/menu/SpiceRackMenu`
- `net/blay09/mods/cookingforblockheads/menu/FridgeMenu`
- `net/blay09/mods/cookingforblockheads/menu/comparator/FavoriteComparator`
- `net/blay09/mods/cookingforblockheads/menu/comparator/ComparatorName`
- `net/blay09/mods/cookingforblockheads/menu/comparator/ComparatorSaturation`
- `net/blay09/mods/cookingforblockheads/menu/comparator/ComparatorHunger`
- `net/blay09/mods/cookingforblockheads/menu/ModMenus`
- `net/blay09/mods/cookingforblockheads/menu/CuttingBoardMenu`
- `net/blay09/mods/cookingforblockheads/menu/slot/SlotOvenFuel`
- `net/blay09/mods/cookingforblockheads/menu/slot/AbstractFakeSlot`
- `net/blay09/mods/cookingforblockheads/menu/slot/CraftMatrixFakeSlot`

