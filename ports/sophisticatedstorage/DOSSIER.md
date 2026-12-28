# Dossier: Sophisticated Storage (`sophisticatedstorage`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/sophisticatedstorage-1.21.1-1.6.10.2206.jar`
- **SHA-512:** `d14fc85b37adcbed18ca6ed0bb15cf6914c40b7b13104864de8e9504c1539fceee7888186c951d78b2245a8c4b1a0ff9329ea7964a96ce51d070e7ffb313b090`
- **Size:** 1,933,125 bytes
- **Loader:** neoforge | **Version:** 1.6.10
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** P3pp3rF1y, Ridanisaurus
- **URL:** https://www.curseforge.com/minecraft/mc-mods/sophisticated-storage
- **Dependencies:** jei, sophisticatedcore
- **Totals:** 403 classes, 59 blockstates, 147 item models, 425 en_us lang keys

## Description

Fancy and functional storage containers.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 6
- **`data/minecraft/`**: `advancement`: 4, `recipe`: 4, `tags`: 3
- **`data/sophisticatedstorage/`**: `recipe`: 347, `advancement`: 328, `loot_table`: 59, `tags`: 3

## Asset Inventory (`assets/`)

- **`assets/minecraft/`**: `atlases`: 1
- **`assets/sophisticatedstorage/`**: `textures`: 343, `models`: 299, `blockstates`: 59, `lang`: 14, `storage_texture_definitions`: 12, `particles`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 233
- `sophisticatedstorage:storage_tier_upgrade`: 35
- `minecraft:crafting_shapeless`: 24
- `sophisticatedstorage:shulker_box_from_vanilla_shapeless`: 17
- `sophisticatedcore:upgrade_next_tier`: 14
- `sophisticatedstorage:storage_tier_upgrade_shapeless`: 7
- `sophisticatedstorage:shulker_box_from_chest`: 6
- `sophisticatedstorage:generic_wood_storage`: 6
- `sophisticatedstorage:double_chest_tier_upgrade`: 5
- `sophisticatedstorage:flat_top_barrel_toggle`: 1
- `sophisticatedstorage:barrel_material`: 1
- `sophisticatedstorage:storage_dye`: 1
- `sophisticatedstorage:double_chest_tier_upgrade_shapeless`: 1

## Top Java Packages

- `net.p3pp3rf1y.sophisticatedstorage.block` (82 classes)
- `net.p3pp3rf1y.sophisticatedstorage.client.render` (64 classes)
- `net.p3pp3rf1y.sophisticatedstorage.item` (26 classes)
- `net.p3pp3rf1y.sophisticatedstorage.client.gui` (25 classes)
- `net.p3pp3rf1y.sophisticatedstorage.crafting` (21 classes)
- `net.p3pp3rf1y.sophisticatedstorage.entity` (16 classes)
- `net.p3pp3rf1y.sophisticatedstorage.init` (16 classes)
- `net.p3pp3rf1y.sophisticatedstorage.upgrades.hopper` (15 classes)
- `net.p3pp3rf1y.sophisticatedstorage.compat.recipeviewers.common` (14 classes)
- `net.p3pp3rf1y.sophisticatedstorage.common.gui` (14 classes)
- `net.p3pp3rf1y.sophisticatedstorage.client` (11 classes)
- `net.p3pp3rf1y.sophisticatedstorage.util` (11 classes)
- `net.p3pp3rf1y.sophisticatedstorage.upgrades.compression` (11 classes)
- `net.p3pp3rf1y.sophisticatedstorage` (10 classes)
- `net.p3pp3rf1y.sophisticatedstorage.data` (10 classes)
- `net.p3pp3rf1y.sophisticatedstorage.network` (8 classes)
- `net.p3pp3rf1y.sophisticatedstorage.compat.recipeviewers.common.subtypes` (6 classes)
- `net.p3pp3rf1y.sophisticatedstorage.compat.recipeviewers.jei` (5 classes)
- `net.p3pp3rf1y.sophisticatedstorage.client.init` (4 classes)
- `net.p3pp3rf1y.sophisticatedstorage.client.particle` (4 classes)

## Key Java Classes (Sample)

### config
- `net/p3pp3rf1y/sophisticatedstorage/Config`
- `net/p3pp3rf1y/sophisticatedstorage/upgrades/hopper/HopperUpgradeConfig`
- `net/p3pp3rf1y/sophisticatedstorage/upgrades/compression/CompressionUpgradeConfig`

### entities
- `net/p3pp3rf1y/sophisticatedstorage/entity/MovingStorageWrapper`
- `net/p3pp3rf1y/sophisticatedstorage/entity/StorageHolderToolHandler`
- `net/p3pp3rf1y/sophisticatedstorage/entity/MovingStorageOpenersCounter`
- `net/p3pp3rf1y/sophisticatedstorage/entity/StorageHolderTierUpgradeHandler`
- `net/p3pp3rf1y/sophisticatedstorage/entity/package-info`
- `net/p3pp3rf1y/sophisticatedstorage/entity/StorageHolderBase`

### events
- `net/p3pp3rf1y/sophisticatedstorage/entity/StorageHolderToolHandler`
- `net/p3pp3rf1y/sophisticatedstorage/entity/StorageHolderTierUpgradeHandler`
- `net/p3pp3rf1y/sophisticatedstorage/settings/StorageSettingsHandler`
- `net/p3pp3rf1y/sophisticatedstorage/client/ClientEventHandler`
- `net/p3pp3rf1y/sophisticatedstorage/common/CommonEventHandler`
- `net/p3pp3rf1y/sophisticatedstorage/block/ContentsFilteredFluidHandler`
- `net/p3pp3rf1y/sophisticatedstorage/block/ContentsFilteredItemHandler`

### network
- `net/p3pp3rf1y/sophisticatedstorage/network/StorageContentsPayload`
- `net/p3pp3rf1y/sophisticatedstorage/network/ScrolledToolPayload`
- `net/p3pp3rf1y/sophisticatedstorage/network/StorageOpennessPayload`
- `net/p3pp3rf1y/sophisticatedstorage/network/RequestControllerTargetHighlightsPayload`
- `net/p3pp3rf1y/sophisticatedstorage/network/OpenStorageInventoryPayload`
- `net/p3pp3rf1y/sophisticatedstorage/network/RequestPlayerSettingsPayload`
- `net/p3pp3rf1y/sophisticatedstorage/network/package-info`
- `net/p3pp3rf1y/sophisticatedstorage/network/RequestStorageContentsPayload`
- `net/p3pp3rf1y/sophisticatedstorage/init/ModPayloads`

### items
- `net/p3pp3rf1y/sophisticatedstorage/item/LegacyStorageBlockDataMigration`
- `net/p3pp3rf1y/sophisticatedstorage/item/StorageItemClient`
- `net/p3pp3rf1y/sophisticatedstorage/item/StorageBlockItem`
- `net/p3pp3rf1y/sophisticatedstorage/item/LinkedStorageTooltip`
- `net/p3pp3rf1y/sophisticatedstorage/item/StorageToolItem`
- `net/p3pp3rf1y/sophisticatedstorage/item/PaintbrushItem`
- `net/p3pp3rf1y/sophisticatedstorage/item/StorageContentsTooltip`
- `net/p3pp3rf1y/sophisticatedstorage/item/StorageLinkedStorageResolver`
- `net/p3pp3rf1y/sophisticatedstorage/item/ChestBlockItem`
- `net/p3pp3rf1y/sophisticatedstorage/item/WoodStorageBlockItem`
- `net/p3pp3rf1y/sophisticatedstorage/item/StorageConnectorBlockItem`
- `net/p3pp3rf1y/sophisticatedstorage/item/BarrelBlockItem`
- `net/p3pp3rf1y/sophisticatedstorage/item/PackingTapeItem`
- `net/p3pp3rf1y/sophisticatedstorage/item/SimpleMaterialBlockItem`
- `net/p3pp3rf1y/sophisticatedstorage/item/ShulkerBoxItem`
- `net/p3pp3rf1y/sophisticatedstorage/item/package-info`
- `net/p3pp3rf1y/sophisticatedstorage/item/StorageTierUpgradeItem`
- `net/p3pp3rf1y/sophisticatedstorage/item/StackStorageWrapper`
- `net/p3pp3rf1y/sophisticatedstorage/init/ModItems`

### blocks
- `net/p3pp3rf1y/sophisticatedstorage/init/ModBlocks`
- `net/p3pp3rf1y/sophisticatedstorage/block/ContentsFilteredFluidHandler`
- `net/p3pp3rf1y/sophisticatedstorage/block/ITierDisplay`
- `net/p3pp3rf1y/sophisticatedstorage/block/ItemContentsStorage`
- `net/p3pp3rf1y/sophisticatedstorage/block/WoodStorageBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/IStorageBlock`
- `net/p3pp3rf1y/sophisticatedstorage/block/BarrelMaterial`
- `net/p3pp3rf1y/sophisticatedstorage/block/IDynamicRenderTracker`
- `net/p3pp3rf1y/sophisticatedstorage/block/BarrelBlock`
- `net/p3pp3rf1y/sophisticatedstorage/block/StorageInputBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/ILockable`
- `net/p3pp3rf1y/sophisticatedstorage/block/DecorationTableBlock`
- `net/p3pp3rf1y/sophisticatedstorage/block/DynamicRenderTracker`
- `net/p3pp3rf1y/sophisticatedstorage/block/IUpgradeDisplay`
- `net/p3pp3rf1y/sophisticatedstorage/block/StorageIOBlock`
- `net/p3pp3rf1y/sophisticatedstorage/block/StorageLinkedStorageJukeboxPlaybackAnchors`
- `net/p3pp3rf1y/sophisticatedstorage/block/StorageIOBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/ControllerBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/IAdditionalDropDataBlock`
- `net/p3pp3rf1y/sophisticatedstorage/block/ContentsFilteredItemHandler`
- `net/p3pp3rf1y/sophisticatedstorage/block/IMaterialHolder`
- `net/p3pp3rf1y/sophisticatedstorage/block/SimpleMaterialBlockData`
- `net/p3pp3rf1y/sophisticatedstorage/block/BarrelBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/ICountDisplay`
- `net/p3pp3rf1y/sophisticatedstorage/block/StorageOutputBlockEntity`

### block_entities
- `net/p3pp3rf1y/sophisticatedstorage/block/WoodStorageBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/StorageInputBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/StorageIOBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/ControllerBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/BarrelBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/StorageOutputBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/StorageConnectorBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/ShulkerBoxBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/StorageBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/LimitedBarrelBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/DecorationTableBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/ChestBlockEntity`
- `net/p3pp3rf1y/sophisticatedstorage/block/StorageLinkBlockEntity`

### menus_screens
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/PaintbrushOverlay`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/StorageMainSettingsTab`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/StorageButtonDefinitions`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/LimitedBarrelSettingsScreen`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/StorageScreen`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/ToolInfoOverlay`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/StorageTranslationHelper`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/SideIOControl`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/StorageItemDisplaySettingsPreviewProvider`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/LimitedBarrelScreen`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/BackToStorageTab`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/StorageSettingsTabControl`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/package-info`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/StorageSettingsScreen`
- `net/p3pp3rf1y/sophisticatedstorage/client/gui/DecorationTableScreen`
- `net/p3pp3rf1y/sophisticatedstorage/common/gui/BlockSide`
- `net/p3pp3rf1y/sophisticatedstorage/common/gui/StorageSettingsContainerMenu`
- `net/p3pp3rf1y/sophisticatedstorage/common/gui/SideIOContainer`
- `net/p3pp3rf1y/sophisticatedstorage/common/gui/LimitedBarrelContainerMenu`
- `net/p3pp3rf1y/sophisticatedstorage/common/gui/DecorationTableInputSlotPreview`
- `net/p3pp3rf1y/sophisticatedstorage/common/gui/LimitedBarrelSettingsContainerMenu`
- `net/p3pp3rf1y/sophisticatedstorage/common/gui/StorageContainerMenu`
- `net/p3pp3rf1y/sophisticatedstorage/common/gui/package-info`
- `net/p3pp3rf1y/sophisticatedstorage/common/gui/DecorationTableMenu`

