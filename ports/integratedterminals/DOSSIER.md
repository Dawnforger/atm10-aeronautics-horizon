# Dossier: IntegratedTerminals (`integratedterminals`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/integratedterminals-1.21.1-neoforge-1.11.1.jar`
- **SHA-512:** `3d93c3e600f71a514aab09d3b8e97dfbfb405e1e761b16b08cab91c10792df6482fcad095fe95bfd3277d0b56f68c2415f5eeabd4d61566d6ea50a8edfef7d11`
- **Size:** 878,291 bytes
- **Loader:** neoforge | **Version:** 1.11.1
- **License:** MIT → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** rubensworks (aka kroeser)
- **URL:** https://www.curseforge.com/minecraft/mc-mods/integrated-terminals
- **Dependencies:** commoncapabilities, cyclopscore, integrateddynamics, integratedterminalscompat
- **Totals:** 305 classes, 4 blockstates, 5 item models, 255 en_us lang keys

## Description

Terminals for managing and overviewing Integrated Dynamics networks.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/curios/`**: `tags`: 1
- **`data/integrateddynamics/`**: `tags`: 1
- **`data/integratedterminals/`**: `recipe`: 8, `advancement`: 6, `c`: 2, `info`: 2, `structure`: 1

## Asset Inventory (`assets/`)

- **`assets/cyclopscore/`**: `integratedterminals`: 29
- **`assets/integratedterminals/`**: `textures`: 13, `models`: 10, `blockstates`: 4, `lang`: 4, `.gitkeep`: 1
- **`assets/integratedterminalscompat/`**: `lang`: 30, `.gitkeep`: 1
- **`assets/minecraft/`**: `atlases`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 3
- `integrateddynamics:drying_basin`: 2
- `integrateddynamics:mechanical_drying_basin`: 2
- `integratedterminals:crafting_special_terminal_storage_portable_ender_upgrade`: 1

## Top Java Packages

- `org.cyclops.integratedterminals.inventory.container` (30 classes)
- `org.cyclops.integratedterminals.core.terminalstorage` (27 classes)
- `org.cyclops.integratedterminals.network.packet` (26 classes)
- `org.cyclops.integratedterminals.client.gui.container.component` (22 classes)
- `org.cyclops.integratedterminals.gametest` (20 classes)
- `org.cyclops.integratedterminals.api.terminalstorage.crafting` (14 classes)
- `org.cyclops.integratedterminals.api.terminalstorage` (13 classes)
- `org.cyclops.integratedterminals.modcompat.integratedcrafting` (9 classes)
- `org.cyclops.integratedterminals.client.gui.container` (9 classes)
- `org.cyclops.integratedterminals.core.terminalstorage.button` (9 classes)
- `org.cyclops.integratedterminals.capability.ingredient` (9 classes)
- `org.cyclops.integratedterminals.core.terminalstorage.location` (8 classes)
- `org.cyclops.integratedterminals.core.terminalstorage.crafting` (8 classes)
- `org.cyclops.integratedterminals.capability.ingredient.sorter` (7 classes)
- `org.cyclops.integratedterminals.part` (7 classes)
- `org.cyclops.integratedterminalscompat.modcompat.common` (7 classes)
- `org.cyclops.integratedterminals` (6 classes)
- `org.cyclops.integratedterminals.client.gui.tooltip` (6 classes)
- `org.cyclops.integratedterminals.core.terminalstorage.query` (6 classes)
- `org.cyclops.integratedterminals.api.terminalstorage.event` (5 classes)

## Key Java Classes (Sample)

### events
- `org/cyclops/integratedterminals/gametest/GameTestTerminalCraftingJobFinishedEvent`
- `org/cyclops/integratedterminals/modcompat/integratedcrafting/CraftingJobFinishedEventForwarder`
- `org/cyclops/integratedterminals/modcompat/integratedcrafting/TerminalStorageTabIngredientCraftingHandlerCraftingNetwork`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientChangeEventPacket`
- `org/cyclops/integratedterminals/core/terminalstorage/crafting/TerminalStorageTabIngredientCraftingHandlers`
- `org/cyclops/integratedterminals/core/terminalstorage/crafting/HandlerWrappedTerminalCraftingOption`
- `org/cyclops/integratedterminals/core/terminalstorage/crafting/TerminalStorageTabIngredientCraftingHandlerRegistry`
- `org/cyclops/integratedterminals/core/terminalstorage/crafting/HandlerWrappedTerminalCraftingPlan`
- `org/cyclops/integratedterminals/capability/ingredient/IngredientComponentTerminalStorageHandlerItemStack`
- `org/cyclops/integratedterminals/capability/ingredient/IngredientComponentTerminalStorageHandlerEnergy`
- `org/cyclops/integratedterminals/capability/ingredient/IngredientComponentTerminalStorageHandlerFluidStack`
- `org/cyclops/integratedterminals/api/terminalstorage/event/TerminalStorageTabClientSearchFieldUpdateEvent`
- `org/cyclops/integratedterminals/api/terminalstorage/event/TerminalStorageTabCommonLoadSlotsEvent`
- `org/cyclops/integratedterminals/api/terminalstorage/event/TerminalCraftingJobFinishedEvent`
- `org/cyclops/integratedterminals/api/terminalstorage/event/TerminalStorageScreenSizeEvent`
- `org/cyclops/integratedterminals/api/terminalstorage/event/TerminalStorageTabClientLoadButtonsEvent`
- `org/cyclops/integratedterminals/api/terminalstorage/crafting/ITerminalStorageTabIngredientCraftingHandler`
- `org/cyclops/integratedterminals/api/terminalstorage/crafting/ITerminalStorageTabIngredientCraftingHandlerRegistry`
- `org/cyclops/integratedterminals/api/ingredient/IIngredientComponentTerminalStorageHandler`
- `org/cyclops/integratedterminalscompat/modcompat/rei/terminalstorage/TerminalStorageReiTransferHandler`
- `org/cyclops/integratedterminalscompat/modcompat/jei/terminalstorage/TerminalStorageRecipeTransferHandler`
- `org/cyclops/integratedterminalscompat/modcompat/jei/terminalstorage/TerminalStorageGuiHandler`
- `org/cyclops/integratedterminalscompat/modcompat/emi/terminalstorage/TerminalStorageEmiRecipeHandler`

### network
- `org/cyclops/integratedterminals/network/packet/CancelCraftingJobPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientSlotClickPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientItemStackCraftingGridSetAutoRefill`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientItemOpenPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientCraftingOptionDataPacketAbstract`
- `org/cyclops/integratedterminals/network/packet/OpenCraftingJobsGuiPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientItemStackCraftingGridClear`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientSlotClickResultPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientItemStackCraftingGridSetResult`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientItemStackCraftingGridShiftClickOutput`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientCraftingOptionsPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientItemStackCraftingGridBalance`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientUpdateActiveStorageIngredientPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientPartOpenPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientMaxQuantityPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientOpenCraftingJobAmountGuiPacket`
- `org/cyclops/integratedterminals/network/packet/OpenCraftingJobsPlanGuiPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientCraftingJobsPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientChangeEventPacket`
- `org/cyclops/integratedterminals/network/packet/CraftingJobFinishedToastPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientItemOpenGenericPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageIngredientOpenCraftingPlanGuiPacket`
- `org/cyclops/integratedterminals/network/packet/TerminalStorageChangeGuiState`
- `org/cyclops/integratedterminalscompat/network/packet/TerminalStorageIngredientItemStackCraftingGridSetRecipe`
- `org/cyclops/integratedterminalscompat/network/packet/TerminalStorageIngredientCraftingJobErrorToastPacket`

### config
- `org/cyclops/integratedterminals/advancement/criterion/TerminalStorageEnderUpgradedTriggerConfig`
- `org/cyclops/integratedterminals/item/ItemTerminalStoragePortableConfig`
- `org/cyclops/integratedterminals/component/DataComponentTerminalStorageInventoriesConfig`
- `org/cyclops/integratedterminals/component/DataComponentTerminalStorageStateConfig`
- `org/cyclops/integratedterminals/component/DataComponentEnderUpgradedConfig`
- `org/cyclops/integratedterminals/recipe/RecipeTerminalStoragePortableEnderUpgradeConfig`
- `org/cyclops/integratedterminals/GeneralConfig`
- `org/cyclops/integratedterminals/inventory/container/ContainerTerminalStorageCraftingPlanPartConfig`
- `org/cyclops/integratedterminals/inventory/container/ContainerTerminalStoragePartConfig`
- `org/cyclops/integratedterminals/inventory/container/ContainerTerminalStorageItemConfig`
- `org/cyclops/integratedterminals/inventory/container/ContainerTerminalStorageCraftingPlanItemConfig`
- `org/cyclops/integratedterminals/inventory/container/ContainerTerminalCraftingJobsConfig`
- `org/cyclops/integratedterminals/inventory/container/ContainerTerminalCraftingJobsPlanConfig`
- `org/cyclops/integratedterminals/inventory/container/ContainerTerminalStorageCraftingOptionAmountItemConfig`
- `org/cyclops/integratedterminals/inventory/container/ContainerTerminalStorageCraftingOptionAmountPartConfig`
- `org/cyclops/integratedterminals/block/BlockChorusGlassConfig`
- `org/cyclops/integratedterminals/block/BlockMenrilGlassConfig`
- `org/cyclops/integratedterminalscompat/modcompat/rei/ReiIntegratedTerminalsConfig`
- `org/cyclops/integratedterminalscompat/modcompat/jei/JEIIntegratedTerminalsConfig`
- `org/cyclops/integratedterminalscompat/modcompat/emi/EmiIntegratedTerminalsConfig`
- `org/cyclops/integratedterminalscompat/GeneralConfig`

### items
- `org/cyclops/integratedterminals/item/ItemTerminalStoragePortable`
- `org/cyclops/integratedterminals/item/ItemTerminalStoragePortableConfig`

### menus_screens
- `org/cyclops/integratedterminals/client/gui/ButtonSort`
- `org/cyclops/integratedterminals/client/gui/image/Images`
- `org/cyclops/integratedterminals/client/gui/tooltip/ClientCraftingOptionSlotsTooltip`
- `org/cyclops/integratedterminals/client/gui/tooltip/ClientCraftingOptionIngredientsTooltip`
- `org/cyclops/integratedterminals/client/gui/tooltip/CraftingOptionMachinesTooltip`
- `org/cyclops/integratedterminals/client/gui/tooltip/CraftingOptionIngredientsTooltip`
- `org/cyclops/integratedterminals/client/gui/tooltip/ClientCraftingOptionMachinesTooltip`
- `org/cyclops/integratedterminals/client/gui/tooltip/TooltipRenderHelpers`
- `org/cyclops/integratedterminals/client/gui/container/ContainerScreenTerminalStorageCraftingOptionAmount`
- `org/cyclops/integratedterminals/client/gui/container/ContainerScreenTerminalCraftingJobs`
- `org/cyclops/integratedterminals/client/gui/container/ContainerScreenTerminalCraftingJobsPlan`
- `org/cyclops/integratedterminals/client/gui/container/component/GuiCraftingPlanFlat`
- `org/cyclops/integratedterminals/client/gui/container/component/CraftingPlanGraphCamera`
- `org/cyclops/integratedterminals/client/gui/container/component/IGuiCraftingPlanView`
- `org/cyclops/integratedterminals/client/gui/container/component/GuiCraftingPlanButtons`
- `org/cyclops/integratedterminals/client/gui/container/component/GuiCraftingPlan`
- `org/cyclops/integratedterminals/client/gui/container/component/GuiCraftingPlanProgressBar`
- `org/cyclops/integratedterminals/client/gui/container/component/CraftingPlanGraphLayout`
- `org/cyclops/integratedterminals/client/gui/container/component/GuiCraftingPlanGraph`
- `org/cyclops/integratedterminals/client/gui/container/component/GuiCraftingPlanHeader`
- `org/cyclops/integratedterminals/client/gui/container/component/GuiCraftingPlanToggler`
- `org/cyclops/integratedterminals/client/gui/container/ContainerScreenTerminalStorage`
- `org/cyclops/integratedterminals/client/gui/container/ContainerScreenTerminalCraftingPlanBase`
- `org/cyclops/integratedterminals/client/gui/container/ContainerScreenTerminalStorageCraftingPlan`
- `org/cyclops/integratedterminals/client/gui/toast/CraftingJobToastHelpers`

### recipes
- `org/cyclops/integratedterminals/recipe/RecipeTerminalStoragePortableEnderUpgradeConfig`

### blocks
- `org/cyclops/integratedterminals/block/BlockChorusGlassConfig`
- `org/cyclops/integratedterminals/block/BlockMenrilGlassConfig`

