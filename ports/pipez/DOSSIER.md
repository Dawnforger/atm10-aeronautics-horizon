# Dossier: Pipez (`pipez`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/pipez-neoforge-1.21.1-1.2.31.jar`
- **SHA-512:** `7291230b62104b73b04564d6d39ba18d11134a5713ee79242c7ae8885d07c4efb5f5d0ab75b8ff9aba3119ed8163d0c5488ad603a2db21b92dc35715b723ce5e`
- **Size:** 456,599 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.2.31
- **License:** All rights reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** Max Henkel
- **URL:** https://www.curseforge.com/minecraft/mc-mods/pipez
- **Dependencies:** jade, jei, mekanism, theoneprobe
- **Totals:** 212 classes, 5 blockstates, 12 item models, 83 en_us lang keys

## Description

Simple and efficient pipes

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 3
- **`data/minecraft/`**: `tags`: 1
- **`data/pipez/`**: `recipe`: 17, `loot_table`: 5, `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/pipez/`**: `models`: 30, `lang`: 16, `textures`: 15, `blockstates`: 5, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 11
- `pipez:copy_components`: 5
- `pipez:clear_components`: 1

## Top Java Packages

- `de.maxhenkel.pipez` (16 classes)
- `de.maxhenkel.pipez.blocks.tileentity` (14 classes)
- `de.maxhenkel.pipez.corelib.inventory` (14 classes)
- `de.maxhenkel.pipez.gui` (11 classes)
- `de.maxhenkel.pipez.datacomponents` (10 classes)
- `de.maxhenkel.pipez.blocks.tileentity.types` (9 classes)
- `de.maxhenkel.pipez.utils` (9 classes)
- `de.maxhenkel.pipez.corelib.client` (9 classes)
- `de.maxhenkel.pipez.corelib.client.obj` (9 classes)
- `de.maxhenkel.pipez.blocks` (8 classes)
- `de.maxhenkel.pipez.gui.containerfactory` (8 classes)
- `de.maxhenkel.pipez.blocks.tileentity.render` (7 classes)
- `de.maxhenkel.pipez.net` (7 classes)
- `de.maxhenkel.pipez.corelib` (7 classes)
- `de.maxhenkel.pipez.corelib.tag` (6 classes)
- `de.maxhenkel.pipez.blocks.tileentity.configuration` (5 classes)
- `de.maxhenkel.pipez.recipes` (5 classes)
- `de.maxhenkel.pipez.corelib.block` (5 classes)
- `de.maxhenkel.pipez.corelib.death` (5 classes)
- `de.maxhenkel.pipez.corelib.helpers` (5 classes)

## Key Java Classes (Sample)

### config
- `de/maxhenkel/pipez/ClientConfig`
- `de/maxhenkel/pipez/ServerConfig`
- `de/maxhenkel/pipez/blocks/tileentity/configuration/CachedPipeConfiguration`
- `de/maxhenkel/pipez/blocks/tileentity/configuration/DistributionCache`
- `de/maxhenkel/pipez/blocks/tileentity/configuration/FilterCache`
- `de/maxhenkel/pipez/blocks/tileentity/configuration/FilterModeCache`
- `de/maxhenkel/pipez/blocks/tileentity/configuration/RedstoneModeCache`
- `de/maxhenkel/pipez/corelib/config/ConfigBase`
- `de/maxhenkel/pipez/corelib/config/DynamicConfig`

### blocks
- `de/maxhenkel/pipez/blocks/ModBlocks`
- `de/maxhenkel/pipez/corelib/block/BlockUtils`
- `de/maxhenkel/pipez/corelib/block/DirectionalVoxelShape`
- `de/maxhenkel/pipez/corelib/block/IItemBlock`
- `de/maxhenkel/pipez/corelib/block/VoxelUtils`

### block_entities
- `de/maxhenkel/pipez/blocks/tileentity/EnergyPipeTileEntity`
- `de/maxhenkel/pipez/blocks/tileentity/FluidPipeTileEntity`
- `de/maxhenkel/pipez/blocks/tileentity/GasPipeTileEntity`
- `de/maxhenkel/pipez/blocks/tileentity/ItemPipeTileEntity`
- `de/maxhenkel/pipez/blocks/tileentity/ModTileEntities`
- `de/maxhenkel/pipez/blocks/tileentity/PipeLogicTileEntity`
- `de/maxhenkel/pipez/blocks/tileentity/PipeTileEntity`
- `de/maxhenkel/pipez/blocks/tileentity/UniversalPipeTileEntity`
- `de/maxhenkel/pipez/blocks/tileentity/UpgradeTileEntity`
- `de/maxhenkel/pipez/blocks/tileentity/configuration/CachedPipeConfiguration`
- `de/maxhenkel/pipez/blocks/tileentity/configuration/DistributionCache`
- `de/maxhenkel/pipez/blocks/tileentity/configuration/FilterCache`
- `de/maxhenkel/pipez/blocks/tileentity/configuration/FilterModeCache`
- `de/maxhenkel/pipez/blocks/tileentity/configuration/RedstoneModeCache`
- `de/maxhenkel/pipez/blocks/tileentity/render/EnergyPipeRenderer`
- `de/maxhenkel/pipez/blocks/tileentity/render/FluidPipeRenderer`
- `de/maxhenkel/pipez/blocks/tileentity/render/GasPipeRenderer`
- `de/maxhenkel/pipez/blocks/tileentity/render/ItemPipeRenderer`
- `de/maxhenkel/pipez/blocks/tileentity/render/PipeRenderer`
- `de/maxhenkel/pipez/blocks/tileentity/render/UniversalPipeRenderer`
- `de/maxhenkel/pipez/blocks/tileentity/types/EnergyPipeType`
- `de/maxhenkel/pipez/blocks/tileentity/types/FluidPipeType`
- `de/maxhenkel/pipez/blocks/tileentity/types/GasPipeType`
- `de/maxhenkel/pipez/blocks/tileentity/types/ItemPipeType`
- `de/maxhenkel/pipez/blocks/tileentity/types/PipeType`

### events
- `de/maxhenkel/pipez/events/BlockEvents`
- `de/maxhenkel/pipez/integration/jei/ExtractScreenHandler`
- `de/maxhenkel/pipez/integration/jei/FilterScreenGhostIngredientHandler`
- `de/maxhenkel/pipez/integration/waila/HUDHandlerPipes`
- `de/maxhenkel/pipez/utils/DummyFluidHandler`
- `de/maxhenkel/pipez/utils/DummyItemHandler`
- `de/maxhenkel/pipez/corelib/death/DeathEvents`
- `de/maxhenkel/pipez/corelib/death/PlayerDeathEvent`
- `de/maxhenkel/pipez/corelib/inventory/RestrictedItemStackHandler`

### menus_screens
- `de/maxhenkel/pipez/gui/Containers`
- `de/maxhenkel/pipez/gui/CycleIconButton`
- `de/maxhenkel/pipez/gui/ExtractContainer`
- `de/maxhenkel/pipez/gui/ExtractScreen`
- `de/maxhenkel/pipez/gui/FilterContainer`
- `de/maxhenkel/pipez/gui/FilterList`
- `de/maxhenkel/pipez/gui/FilterScreen`
- `de/maxhenkel/pipez/gui/IPipeContainer`
- `de/maxhenkel/pipez/gui/UpgradeSlot`
- `de/maxhenkel/pipez/gui/WidgetBase`
- `de/maxhenkel/pipez/gui/containerfactory/FilterContainerFactory`
- `de/maxhenkel/pipez/gui/containerfactory/FilterContainerProvider`
- `de/maxhenkel/pipez/gui/containerfactory/PipeContainerFactory`
- `de/maxhenkel/pipez/gui/containerfactory/PipeContainerProvider`

### items
- `de/maxhenkel/pipez/items/ModItems`
- `de/maxhenkel/pipez/corelib/item/ItemUtils`
- `de/maxhenkel/pipez/corelib/item/NonNullListCollector`

### entities
- `de/maxhenkel/pipez/corelib/entity/EntityUtils`

