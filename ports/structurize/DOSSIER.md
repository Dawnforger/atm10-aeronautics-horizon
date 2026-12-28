# Dossier: Structurize (`structurize`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/structurize-1.0.832-1.21.1.jar`
- **SHA-512:** `0d535f32033d4e2369e35c061cfc4efa994836d5bacd2d503765b79857728ef69297a6997c30e44ecfd74c058b8e7e4624c85dfbc1993013e8c20110afaf7945`
- **Size:** 1,063,849 bytes
- **Loader:** neoforge | **Version:** 1.0.832-1.21.1
- **License:** GPL 3.0 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** LDT Team
- **URL:** https://minecolonies.com/
- **Dependencies:** blockui, domum_ornamentum
- **Totals:** 268 classes, 10 blockstates, 14 item models, 236 en_us lang keys

## Description

An astonishing way to copy & paste structures!

Allows you to:
 - save structures of your choice into a file of small size
 - load them back and place them anywhere anytime
 - create various shapes using math formulas
 - and many other nice things a great builder would love to have!

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/structurize/`**: `tags`: 7, `recipe`: 6

## Asset Inventory (`assets/`)

- **`assets/structurize/`**: `textures`: 287, `models`: 21, `gui`: 14, `blockstates`: 10, `schematics`: 1, `shaders`: 1, `lang`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 6

## Top Java Packages

- `com.ldtteam.structurize.client.gui` (30 classes)
- `com.ldtteam.structurize.placement.handlers.placement` (29 classes)
- `com.ldtteam.structurize.network.messages` (26 classes)
- `com.ldtteam.structurize.util` (22 classes)
- `com.ldtteam.structurize.storage` (19 classes)
- `com.ldtteam.structurize.placement` (18 classes)
- `com.ldtteam.structurize.api` (14 classes)
- `com.ldtteam.structurize.items` (13 classes)
- `com.ldtteam.structurize.client` (12 classes)
- `com.ldtteam.structurize.commands` (11 classes)
- `com.ldtteam.structurize.operations` (9 classes)
- `com.ldtteam.structurize.event` (8 classes)
- `com.ldtteam.structurize.blueprints.v1` (7 classes)
- `com.ldtteam.structurize.blocks.interfaces` (6 classes)
- `com.ldtteam.structurize.client.gui.util` (6 classes)
- `com.ldtteam.structurize.api.constants` (5 classes)
- `com.ldtteam.structurize.blocks.schematic` (4 classes)
- `com.ldtteam.structurize.datagen` (3 classes)
- `com.ldtteam.structurize.blueprints` (3 classes)
- `com.ldtteam.structurize.placement.structure` (3 classes)

## Key Java Classes (Sample)

### block_entities
- `com/ldtteam/structurize/datagen/BlockEntityTagProvider`
- `com/ldtteam/structurize/blockentities/BlockEntityTagSubstitution`
- `com/ldtteam/structurize/util/BlockEntityInfo`
- `com/ldtteam/structurize/api/IRotatableBlockEntity`

### commands
- `com/ldtteam/structurize/commands/PasteFolderCommand`
- `com/ldtteam/structurize/commands/AbstractCommand`
- `com/ldtteam/structurize/commands/UpdateSchematicsCommand`
- `com/ldtteam/structurize/commands/UpdateSchematicPackCommand`
- `com/ldtteam/structurize/commands/EntryPoint`
- `com/ldtteam/structurize/commands/ScanCommand`
- `com/ldtteam/structurize/commands/PasteCommand`
- `com/ldtteam/structurize/commands/UpgradeCommand`

### network
- `com/ldtteam/structurize/network/messages/ItemMiddleMouseMessage`
- `com/ldtteam/structurize/network/messages/TransferStructurePackToClient`
- `com/ldtteam/structurize/network/messages/ClientBlueprintRequestMessage`
- `com/ldtteam/structurize/network/messages/BlueprintSyncMessage`
- `com/ldtteam/structurize/network/messages/AbsorbBlockMessage`
- `com/ldtteam/structurize/network/messages/NotifyClientAboutStructurePacksMessage`
- `com/ldtteam/structurize/network/messages/ReplaceBlockMessage`
- `com/ldtteam/structurize/network/messages/OperationHistoryMessage`
- `com/ldtteam/structurize/network/messages/RemoveBlockMessage`
- `com/ldtteam/structurize/network/messages/SyncPreviewCacheToServer`
- `com/ldtteam/structurize/network/messages/SyncSettingsToServer`
- `com/ldtteam/structurize/network/messages/ScanOnServerMessage`
- `com/ldtteam/structurize/network/messages/SyncPreviewCacheToClient`
- `com/ldtteam/structurize/network/messages/UpdateScanToolMessage`
- `com/ldtteam/structurize/network/messages/BuildToolPlacementMessage`
- `com/ldtteam/structurize/network/messages/UpdateClientRender`
- `com/ldtteam/structurize/network/messages/UndoRedoMessage`
- `com/ldtteam/structurize/network/messages/RemoveEntityMessage`
- `com/ldtteam/structurize/network/messages/ScanToolTeleportMessage`
- `com/ldtteam/structurize/network/messages/NotifyServerAboutStructurePacksMessage`
- `com/ldtteam/structurize/network/messages/SetTagInTool`
- `com/ldtteam/structurize/network/messages/SaveScanMessage`
- `com/ldtteam/structurize/network/messages/AddRemoveTagMessage`
- `com/ldtteam/structurize/network/messages/ShowScanMessage`
- `com/ldtteam/structurize/network/messages/FillTopPlaceholderMessage`

### events
- `com/ldtteam/structurize/storage/SurvivalBlueprintHandlers`
- `com/ldtteam/structurize/storage/ISurvivalBlueprintHandler`
- `com/ldtteam/structurize/blocks/interfaces/ISpecialCreativeHandlerAnchorBlock`
- `com/ldtteam/structurize/event/ClientLifecycleSubscriber`
- `com/ldtteam/structurize/event/WorldRenderContext`
- `com/ldtteam/structurize/event/LifecycleSubscriber`
- `com/ldtteam/structurize/event/ClientEventSubscriber`
- `com/ldtteam/structurize/event/EventSubscriber`
- `com/ldtteam/structurize/placement/structure/CreativeStructureHandler`
- `com/ldtteam/structurize/placement/structure/AbstractStructureHandler`
- `com/ldtteam/structurize/placement/structure/IStructureHandler`
- `com/ldtteam/structurize/placement/handlers/placement/PlacementError`
- `com/ldtteam/structurize/placement/handlers/placement/DoDoorBlockPlacementHandler`
- `com/ldtteam/structurize/placement/handlers/placement/DoBlockPlacementHandler`
- `com/ldtteam/structurize/placement/handlers/placement/BlockTagSubstitutionPlacementHandler`
- `com/ldtteam/structurize/placement/handlers/placement/PlacementHandlers`
- `com/ldtteam/structurize/placement/handlers/placement/IPlacementHandler`
- `com/ldtteam/structurize/client/BlueprintHandler`
- `com/ldtteam/structurize/client/BlueprintEntityInfoTransformHandler`
- `com/ldtteam/structurize/client/BlueprintBlockInfoTransformHandler`

### config
- `com/ldtteam/structurize/config/ServerConfiguration`
- `com/ldtteam/structurize/config/ClientConfiguration`

### blocks
- `com/ldtteam/structurize/blocks/ModBlocks`

### items
- `com/ldtteam/structurize/items/ModItems`

### menus_screens
- `com/ldtteam/structurize/client/gui/WindowSelectRes`
- `com/ldtteam/structurize/client/gui/WindowShapeTool`
- `com/ldtteam/structurize/client/gui/WindowBlockGetterContents`
- `com/ldtteam/structurize/client/gui/util/InputFilters`
- `com/ldtteam/structurize/client/gui/util/ItemUtil`
- `com/ldtteam/structurize/client/gui/util/ItemPositionsStorage`
- `com/ldtteam/structurize/client/gui/WindowExtendedBuildTool`
- `com/ldtteam/structurize/client/gui/AbstractBlueprintManipulationWindow`
- `com/ldtteam/structurize/client/gui/WindowSwitchPack`
- `com/ldtteam/structurize/client/gui/WindowTagTool`
- `com/ldtteam/structurize/client/gui/WindowUndoRedo`
- `com/ldtteam/structurize/client/gui/WindowReplaceBlock`
- `com/ldtteam/structurize/client/gui/AbstractWindowSkeleton`
- `com/ldtteam/structurize/client/gui/WindowScan`

