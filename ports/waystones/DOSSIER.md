# Dossier: Waystones (`waystones`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/waystones-neoforge-1.21.1-21.1.46.jar`
- **SHA-512:** `ca90b58d884d4bc2b08a870484ae7ede397e71d31eaaf01ff2603ad498d584763e099c2094e57031522385339705d2c011ed4910bf36efae688e64935b49ece9`
- **Size:** 1,223,229 bytes
- **Loader:** neoforge | **Version:** 21.1.46
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** BlayTheNinth
- **URL:** https://mods.twelveiterations.com/minecraft/waystones
- **Dependencies:** balm
- **Totals:** 380 classes, 44 blockstates, 60 item models, 361 en_us lang keys

## Description

Teleport back to activated waystones. For Survival, Adventure or Servers.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 1
- **`data/minecraft/`**: `tags`: 2
- **`data/waystones/`**: `advancement`: 54, `recipe`: 54, `loot_table`: 42, `tags`: 26, `worldgen`: 25, `rs_pool_additions`: 22, `rs_pieces_spawn_counts`: 12, `lithostitched`: 5, `structure`: 3, `unbreakables`: 1

## Asset Inventory (`assets/`)

- **`assets/waystones/`**: `models`: 93, `textures`: 88, `blockstates`: 44, `lang`: 23

## Recipe Types

- `minecraft:crafting_shaped`: 48
- `minecraft:crafting_shapeless`: 6

## Top Java Packages

- `net.blay09.mods.waystones.requirement` (47 classes)
- `net.blay09.mods.waystones.client.gui.widget` (33 classes)
- `net.blay09.mods.waystones.api` (24 classes)
- `net.blay09.mods.waystones.network.message` (24 classes)
- `net.blay09.mods.waystones.core` (22 classes)
- `net.blay09.mods.waystones.api.event` (21 classes)
- `net.blay09.mods.waystones.api.error` (20 classes)
- `net.blay09.mods.waystones.compat` (16 classes)
- `net.blay09.mods.waystones.item` (16 classes)
- `net.blay09.mods.waystones.config` (14 classes)
- `net.blay09.mods.waystones.client.gui.screen` (13 classes)
- `net.blay09.mods.waystones.menu` (12 classes)
- `net.blay09.mods.waystones.worldgen.namegen` (12 classes)
- `net.blay09.mods.waystones.block.entity` (11 classes)
- `net.blay09.mods.waystones.client.requirement` (11 classes)
- `net.blay09.mods.waystones.client` (10 classes)
- `net.blay09.mods.waystones.block` (9 classes)
- `net.blay09.mods.waystones.api.requirement` (8 classes)
- `net.blay09.mods.waystones.mixin` (8 classes)
- `net.blay09.mods.waystones.handler` (7 classes)

## Key Java Classes (Sample)

### events
- `net/blay09/mods/waystones/api/event/BuildWaystoneSelectionMenuEvent`
- `net/blay09/mods/waystones/api/event/CollectDefaultWaystoneGroupsEvent`
- `net/blay09/mods/waystones/api/event/CollectDynamicWaystoneGroupsEvent`
- `net/blay09/mods/waystones/api/event/EventResult`
- `net/blay09/mods/waystones/api/event/GenerateWaystoneNameEvent`
- `net/blay09/mods/waystones/api/event/WaystoneActivatedEvent`
- `net/blay09/mods/waystones/api/event/WaystoneInitializedEvent`
- `net/blay09/mods/waystones/api/event/WaystoneRemoveReceivedEvent`
- `net/blay09/mods/waystones/api/event/WaystoneRemovedEvent`
- `net/blay09/mods/waystones/api/event/WaystoneTeleportEntityEvent`
- `net/blay09/mods/waystones/api/event/WaystoneTeleportEvent`
- `net/blay09/mods/waystones/api/event/WaystoneUpdateReceivedEvent`
- `net/blay09/mods/waystones/api/event/WaystoneUpdatedEvent`
- `net/blay09/mods/waystones/api/event/WaystonesListReceivedEvent`
- `net/blay09/mods/waystones/api/event/WaystonesLoadedEvent`
- `net/blay09/mods/waystones/client/ClientEpitaphActivationHandler`
- `net/blay09/mods/waystones/client/InventoryButtonGuiHandler`
- `net/blay09/mods/waystones/client/ModClientEventHandlers`
- `net/blay09/mods/waystones/handler/EpitaphDeathHandler`
- `net/blay09/mods/waystones/handler/LoginHandler`
- `net/blay09/mods/waystones/handler/ModEventHandlers`
- `net/blay09/mods/waystones/handler/WarpDamageResetHandler`
- `net/blay09/mods/waystones/handler/WarpStoneFOVHandler`
- `net/blay09/mods/waystones/handler/WaystoneActivationStatHandler`
- `net/blay09/mods/waystones/handler/WaystoneDebugHandler`

### blocks
- `net/blay09/mods/waystones/block/FleetingMemorialBlock`
- `net/blay09/mods/waystones/block/ModBlocks`
- `net/blay09/mods/waystones/block/PortstoneBlock`
- `net/blay09/mods/waystones/block/SharestoneBlock`
- `net/blay09/mods/waystones/block/WarpPlateBlock`
- `net/blay09/mods/waystones/block/WarpPortalBlock`
- `net/blay09/mods/waystones/block/WaystoneBlock`
- `net/blay09/mods/waystones/block/WaystoneBlockBase`
- `net/blay09/mods/waystones/block/entity/FleetingMemorialBlockEntity`
- `net/blay09/mods/waystones/block/entity/ModBlockEntities`
- `net/blay09/mods/waystones/block/entity/PortstoneBlockEntity`
- `net/blay09/mods/waystones/block/entity/SharestoneBlockEntity`
- `net/blay09/mods/waystones/block/entity/WarpPlateBlockEntity`
- `net/blay09/mods/waystones/block/entity/WarpPortalBlockEntity`
- `net/blay09/mods/waystones/block/entity/WaystoneBlockEntity`
- `net/blay09/mods/waystones/block/entity/WaystoneBlockEntityBase`

### block_entities
- `net/blay09/mods/waystones/block/entity/FleetingMemorialBlockEntity`
- `net/blay09/mods/waystones/block/entity/PortstoneBlockEntity`
- `net/blay09/mods/waystones/block/entity/SharestoneBlockEntity`
- `net/blay09/mods/waystones/block/entity/WarpPlateBlockEntity`
- `net/blay09/mods/waystones/block/entity/WarpPortalBlockEntity`
- `net/blay09/mods/waystones/block/entity/WaystoneBlockEntity`
- `net/blay09/mods/waystones/block/entity/WaystoneBlockEntityBase`

### entities
- `net/blay09/mods/waystones/block/entity/FleetingMemorialBlockEntity`
- `net/blay09/mods/waystones/block/entity/ModBlockEntities`
- `net/blay09/mods/waystones/block/entity/PortstoneBlockEntity`
- `net/blay09/mods/waystones/block/entity/SharestoneBlockEntity`
- `net/blay09/mods/waystones/block/entity/WarpPlateBlockEntity`
- `net/blay09/mods/waystones/block/entity/WarpPortalBlockEntity`
- `net/blay09/mods/waystones/block/entity/WaystoneBlockEntity`
- `net/blay09/mods/waystones/block/entity/WaystoneBlockEntityBase`

### menus_screens
- `net/blay09/mods/waystones/client/gui/screen/AdminSelectionScreen`
- `net/blay09/mods/waystones/client/gui/screen/InventoryButtonReturnConfirmScreen`
- `net/blay09/mods/waystones/client/gui/screen/ManageWaystoneGroupsScreen`
- `net/blay09/mods/waystones/client/gui/screen/ManageWaystonesScreen`
- `net/blay09/mods/waystones/client/gui/screen/PersonalWaystoneSettingsScreen`
- `net/blay09/mods/waystones/client/gui/screen/SharestoneSelectionScreen`
- `net/blay09/mods/waystones/client/gui/screen/WaystoneContainerScreen`
- `net/blay09/mods/waystones/client/gui/screen/WaystoneEditScreen`
- `net/blay09/mods/waystones/client/gui/screen/WaystoneGroupEditScreen`
- `net/blay09/mods/waystones/client/gui/screen/WaystoneModifierScreen`
- `net/blay09/mods/waystones/client/gui/screen/WaystoneSelectionScreen`
- `net/blay09/mods/waystones/client/gui/screen/WaystoneSelectionScreenBase`
- `net/blay09/mods/waystones/client/gui/widget/AbstractWaystoneButton`
- `net/blay09/mods/waystones/client/gui/widget/AbstractWaystoneList`
- `net/blay09/mods/waystones/client/gui/widget/BackToWaystoneSelectionButton`
- `net/blay09/mods/waystones/client/gui/widget/ColorButton`
- `net/blay09/mods/waystones/client/gui/widget/CreateWaystoneGroupButton`
- `net/blay09/mods/waystones/client/gui/widget/DragHandleButton`
- `net/blay09/mods/waystones/client/gui/widget/EditWaystoneButton`
- `net/blay09/mods/waystones/client/gui/widget/GroupColor`
- `net/blay09/mods/waystones/client/gui/widget/ListDragController`
- `net/blay09/mods/waystones/client/gui/widget/ManageWaystoneButton`
- `net/blay09/mods/waystones/client/gui/widget/ManageWaystoneGroupButton`
- `net/blay09/mods/waystones/client/gui/widget/ManageWaystoneGroupsButton`
- `net/blay09/mods/waystones/client/gui/widget/ManageWaystoneGroupsList`

### commands
- `net/blay09/mods/waystones/command/CountWaystonesCommand`
- `net/blay09/mods/waystones/command/ModCommands`
- `net/blay09/mods/waystones/command/OpenPlayerWaystonesGuiCommand`
- `net/blay09/mods/waystones/command/WaystoneOwnership`

### config
- `net/blay09/mods/waystones/config/DimensionalWarp`
- `net/blay09/mods/waystones/config/InventoryButtonMode`
- `net/blay09/mods/waystones/config/WaystonesConfig`
- `net/blay09/mods/waystones/config/WaystonesConfigData`
- `net/blay09/mods/waystones/config/WorldGenStyle`
- `net/blay09/mods/waystones/migration/ConfigMigration`
- `net/blay09/mods/waystones/network/message/SyncWaystonesConfigMessage`
- `net/blay09/mods/waystones/requirement/ConfiguredCondition`
- `net/blay09/mods/waystones/requirement/ConfiguredRequirement`
- `net/blay09/mods/waystones/requirement/ConfiguredRequirementModifier`

### items
- `net/blay09/mods/waystones/item/AbstractAttunedShardItem`
- `net/blay09/mods/waystones/item/AttunedShardItem`
- `net/blay09/mods/waystones/item/BlankScrollItem`
- `net/blay09/mods/waystones/item/BoundScrollItem`
- `net/blay09/mods/waystones/item/CrumblingAttunedShardItem`
- `net/blay09/mods/waystones/item/ModItems`
- `net/blay09/mods/waystones/item/PortalScrollItem`
- `net/blay09/mods/waystones/item/ReturnScrollItem`
- `net/blay09/mods/waystones/item/ScrollItemBase`
- `net/blay09/mods/waystones/item/ShardItem`
- `net/blay09/mods/waystones/item/TwinboundFeatherItem`
- `net/blay09/mods/waystones/item/WarpDustItem`
- `net/blay09/mods/waystones/item/WarpScrollItem`
- `net/blay09/mods/waystones/item/WarpStoneItem`

### network
- `net/blay09/mods/waystones/network/ModNetworking`
- `net/blay09/mods/waystones/network/message/ClientboundEntityPositionSyncMessage`
- `net/blay09/mods/waystones/network/message/ClientboundEpitaphActivationPacket`
- `net/blay09/mods/waystones/network/message/ClientboundSetPreferencesPacket`
- `net/blay09/mods/waystones/network/message/ClientboundWaystoneGroupsPacket`
- `net/blay09/mods/waystones/network/message/EditWaystoneMessage`
- `net/blay09/mods/waystones/network/message/InventoryButtonMessage`
- `net/blay09/mods/waystones/network/message/KnownWaystonesMessage`
- `net/blay09/mods/waystones/network/message/PlayerWaystoneCooldownsMessage`
- `net/blay09/mods/waystones/network/message/RemoveWaystoneMessage`
- `net/blay09/mods/waystones/network/message/RequestEditWaystoneMessage`
- `net/blay09/mods/waystones/network/message/RequestManageWaystoneModifiersMessage`
- `net/blay09/mods/waystones/network/message/SelectWaystoneMessage`
- `net/blay09/mods/waystones/network/message/ServerboundEditWaystoneGroupPacket`
- `net/blay09/mods/waystones/network/message/ServerboundPersonalWaystoneSettingsPacket`
- `net/blay09/mods/waystones/network/message/ServerboundRemoveWaystoneGroupPacket`
- `net/blay09/mods/waystones/network/message/ServerboundSetPreferencesPacket`
- `net/blay09/mods/waystones/network/message/ServerboundSortWaystoneGroupPacket`
- `net/blay09/mods/waystones/network/message/SortWaystoneMessage`
- `net/blay09/mods/waystones/network/message/SortingIndexMessage`
- `net/blay09/mods/waystones/network/message/SyncWaystonesConfigMessage`
- `net/blay09/mods/waystones/network/message/TeleportEffectMessage`
- `net/blay09/mods/waystones/network/message/UpdateWaystoneMessage`
- `net/blay09/mods/waystones/network/message/WarpPlateEjectEffectMessage`
- `net/blay09/mods/waystones/network/message/WaystoneRemovedMessage`

### recipes
- `net/blay09/mods/waystones/recipe/WaystoneRecipeInput`

