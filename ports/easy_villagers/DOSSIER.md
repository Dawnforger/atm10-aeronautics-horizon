# Dossier: Easy Villagers (`easy_villagers`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/easy-villagers-neoforge-1.21.1-1.1.49.jar`
- **SHA-512:** `8d74ed2130cc8b5b07b71378abb645f2e6326580b5f3a8ceb5ab3ae7be8a80d17b2e9afb302b82173d572f65e415696786de58676968c818879731404e23806e`
- **Size:** 456,636 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.1.49
- **License:** All rights reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** Max Henkel
- **URL:** https://www.curseforge.com/minecraft/mc-mods/easy-villagers
- **Dependencies:** jade, jei, theoneprobe
- **Totals:** 209 classes, 8 blockstates, 9 item models, 32 en_us lang keys

## Description

Easy Villagers

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/easy_villagers/`**: `loot_table`: 7, `recipe`: 7, `tags`: 1
- **`data/minecraft/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/easy_villagers/`**: `models`: 18, `lang`: 16, `blockstates`: 8, `textures`: 8, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 7

## Top Java Packages

- `de.maxhenkel.easyvillagers.blocks` (27 classes)
- `de.maxhenkel.easyvillagers.gui` (26 classes)
- `de.maxhenkel.easyvillagers.corelib.inventory` (14 classes)
- `de.maxhenkel.easyvillagers.blocks.tileentity` (13 classes)
- `de.maxhenkel.easyvillagers.blocks.tileentity.render` (10 classes)
- `de.maxhenkel.easyvillagers.items.render` (10 classes)
- `de.maxhenkel.easyvillagers.corelib.client` (9 classes)
- `de.maxhenkel.easyvillagers.corelib.client.obj` (9 classes)
- `de.maxhenkel.easyvillagers` (8 classes)
- `de.maxhenkel.easyvillagers.corelib` (7 classes)
- `de.maxhenkel.easyvillagers.corelib.tag` (6 classes)
- `de.maxhenkel.easyvillagers.events` (5 classes)
- `de.maxhenkel.easyvillagers.corelib.block` (5 classes)
- `de.maxhenkel.easyvillagers.corelib.death` (5 classes)
- `de.maxhenkel.easyvillagers.corelib.helpers` (5 classes)
- `de.maxhenkel.easyvillagers.datacomponents` (4 classes)
- `de.maxhenkel.easyvillagers.integration.waila` (4 classes)
- `de.maxhenkel.easyvillagers.net` (4 classes)
- `de.maxhenkel.easyvillagers.corelib.blockentity` (4 classes)
- `de.maxhenkel.easyvillagers.corelib.config` (3 classes)

## Key Java Classes (Sample)

### config
- `de/maxhenkel/easyvillagers/ClientConfig`
- `de/maxhenkel/easyvillagers/ServerConfig`
- `de/maxhenkel/easyvillagers/corelib/config/ConfigBase`
- `de/maxhenkel/easyvillagers/corelib/config/DynamicConfig`

### events
- `de/maxhenkel/easyvillagers/MultiItemStackHandler`
- `de/maxhenkel/easyvillagers/OutputItemHandler`
- `de/maxhenkel/easyvillagers/events/BlockEvents`
- `de/maxhenkel/easyvillagers/events/GuiEvents`
- `de/maxhenkel/easyvillagers/events/ModSoundEvents`
- `de/maxhenkel/easyvillagers/events/VillagerEvents`
- `de/maxhenkel/easyvillagers/gui/VillagerItemStackHandler`
- `de/maxhenkel/easyvillagers/integration/waila/HUDHandlerBreeder`
- `de/maxhenkel/easyvillagers/integration/waila/HUDHandlerConverter`
- `de/maxhenkel/easyvillagers/integration/waila/HUDHandlerVillager`
- `de/maxhenkel/easyvillagers/corelib/death/DeathEvents`
- `de/maxhenkel/easyvillagers/corelib/death/PlayerDeathEvent`
- `de/maxhenkel/easyvillagers/corelib/inventory/RestrictedItemStackHandler`

### blocks
- `de/maxhenkel/easyvillagers/blocks/ModBlocks`
- `de/maxhenkel/easyvillagers/corelib/block/BlockUtils`
- `de/maxhenkel/easyvillagers/corelib/block/DirectionalVoxelShape`
- `de/maxhenkel/easyvillagers/corelib/block/IItemBlock`
- `de/maxhenkel/easyvillagers/corelib/block/VoxelUtils`

### block_entities
- `de/maxhenkel/easyvillagers/blocks/tileentity/AutoTraderTileentity`
- `de/maxhenkel/easyvillagers/blocks/tileentity/BreederTileentity`
- `de/maxhenkel/easyvillagers/blocks/tileentity/ConverterTileentity`
- `de/maxhenkel/easyvillagers/blocks/tileentity/FakeWorldTileentity`
- `de/maxhenkel/easyvillagers/blocks/tileentity/FarmerTileentity`
- `de/maxhenkel/easyvillagers/blocks/tileentity/IncubatorTileentity`
- `de/maxhenkel/easyvillagers/blocks/tileentity/InventoryViewerTileentity`
- `de/maxhenkel/easyvillagers/blocks/tileentity/IronFarmTileentity`
- `de/maxhenkel/easyvillagers/blocks/tileentity/ModTileEntities`
- `de/maxhenkel/easyvillagers/blocks/tileentity/SyncableTileentity`
- `de/maxhenkel/easyvillagers/blocks/tileentity/TraderTileentity`
- `de/maxhenkel/easyvillagers/blocks/tileentity/TraderTileentityBase`
- `de/maxhenkel/easyvillagers/blocks/tileentity/VillagerTileentity`
- `de/maxhenkel/easyvillagers/blocks/tileentity/render/AutoTraderRenderer`
- `de/maxhenkel/easyvillagers/blocks/tileentity/render/BlockRendererBase`
- `de/maxhenkel/easyvillagers/blocks/tileentity/render/BreederRenderer`
- `de/maxhenkel/easyvillagers/blocks/tileentity/render/ConverterRenderer`
- `de/maxhenkel/easyvillagers/blocks/tileentity/render/FarmerRenderer`
- `de/maxhenkel/easyvillagers/blocks/tileentity/render/IncubatorRenderer`
- `de/maxhenkel/easyvillagers/blocks/tileentity/render/InventoryViewerRenderer`
- `de/maxhenkel/easyvillagers/blocks/tileentity/render/IronFarmRenderer`
- `de/maxhenkel/easyvillagers/blocks/tileentity/render/TraderRenderer`
- `de/maxhenkel/easyvillagers/blocks/tileentity/render/VillagerRendererBase`
- `de/maxhenkel/easyvillagers/datacomponents/VillagerBlockEntityData`
- `de/maxhenkel/easyvillagers/loottable/CopyBlockEntityData`

### entities
- `de/maxhenkel/easyvillagers/entity/EasyVillagerEntity`
- `de/maxhenkel/easyvillagers/corelib/entity/EntityUtils`

### menus_screens
- `de/maxhenkel/easyvillagers/gui/ArrowButton`
- `de/maxhenkel/easyvillagers/gui/AutoTraderContainer`
- `de/maxhenkel/easyvillagers/gui/AutoTraderScreen`
- `de/maxhenkel/easyvillagers/gui/BreederContainer`
- `de/maxhenkel/easyvillagers/gui/BreederScreen`
- `de/maxhenkel/easyvillagers/gui/Containers`
- `de/maxhenkel/easyvillagers/gui/ConverterContainer`
- `de/maxhenkel/easyvillagers/gui/ConverterScreen`
- `de/maxhenkel/easyvillagers/gui/CycleTradesButton`
- `de/maxhenkel/easyvillagers/gui/FoodSlot`
- `de/maxhenkel/easyvillagers/gui/IncubatorContainer`
- `de/maxhenkel/easyvillagers/gui/IncubatorScreen`
- `de/maxhenkel/easyvillagers/gui/InputOutputContainer`
- `de/maxhenkel/easyvillagers/gui/InputOutputScreen`
- `de/maxhenkel/easyvillagers/gui/InventoryViewerContainer`
- `de/maxhenkel/easyvillagers/gui/InventoryViewerScreen`
- `de/maxhenkel/easyvillagers/gui/OutputContainer`
- `de/maxhenkel/easyvillagers/gui/OutputScreen`
- `de/maxhenkel/easyvillagers/gui/VillagerContainerBase`
- `de/maxhenkel/easyvillagers/gui/VillagerConvertSlot`
- `de/maxhenkel/easyvillagers/gui/VillagerIncubateSlot`
- `de/maxhenkel/easyvillagers/gui/VillagerInventorySlot`
- `de/maxhenkel/easyvillagers/gui/VillagerItemStackHandler`

### items
- `de/maxhenkel/easyvillagers/items/ModItems`
- `de/maxhenkel/easyvillagers/corelib/item/ItemUtils`
- `de/maxhenkel/easyvillagers/corelib/item/NonNullListCollector`

