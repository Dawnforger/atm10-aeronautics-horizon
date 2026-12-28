# Dossier: LogisticsNetworks (`logisticsnetworks`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/logisticsnetworks-1.21.1-1.17.2.jar`
- **SHA-512:** `4ec995478936b4b18ba29e0624be74d2d20f7f12d29d56b762216447e3ac67d7ab9f4b45c16641302c4f94eed4bf72266b8b7206e2e17a4b07ff78d98efef6e2`
- **Size:** 2,169,560 bytes
- **Loader:** neoforge | **Version:** 1.17.2
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** AlmanX21
- **URL:** -
- **Dependencies:** ae2, ars_nouveau, buildinggadgets2, computercraft, create, guideme, iris, jade, jei, mekanism, refinedstorage, sophisticatedcore
- **Totals:** 613 classes, 2 blockstates, 23 item models, 729 en_us lang keys

## Description

High level, extremely lag friendly logistics mod

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/logisticsnetworks/`**: `recipe`: 14, `tags`: 7, `loot_table`: 2, `upgrade-limits.json`: 1, `advancement`: 1
- **`data/sable/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/logisticsnetworks/`**: `guides`: 122, `textures`: 35, `models`: 28, `lang`: 3, `blockstates`: 2, `guideme_guides`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 13
- `logisticsnetworks:filter_copy_clear`: 1

## Top Java Packages

- `me.almana.logisticsnetworks.network` (95 classes)
- `me.almana.logisticsnetworks.client.screen` (65 classes)
- `me.almana.logisticsnetworks.logic` (51 classes)
- `me.almana.logisticsnetworks.integration.storage` (40 classes)
- `me.almana.logisticsnetworks.filter` (38 classes)
- `me.almana.logisticsnetworks.data` (36 classes)
- `me.almana.logisticsnetworks.component` (34 classes)
- `me.almana.logisticsnetworks.client` (33 classes)
- `me.almana.logisticsnetworks.logic.async` (28 classes)
- `me.almana.logisticsnetworks.menu` (27 classes)
- `me.almana.logisticsnetworks.item` (23 classes)
- `me.almana.logisticsnetworks.client.flow` (20 classes)
- `me.almana.logisticsnetworks.integration.ae2` (12 classes)
- `me.almana.logisticsnetworks.data.graph` (10 classes)
- `me.almana.logisticsnetworks.integration.buildinggadgets.mixin` (8 classes)
- `me.almana.logisticsnetworks.client.graph` (8 classes)
- `me.almana.logisticsnetworks.integration.jei` (7 classes)
- `me.almana.logisticsnetworks.client.theme` (7 classes)
- `me.almana.logisticsnetworks.integration.refinedstorage` (6 classes)
- `me.almana.logisticsnetworks.integration.create` (5 classes)

## Key Java Classes (Sample)

### config
- `me/almana/logisticsnetworks/upgrade/UpgradeLimitsConfig`
- `me/almana/logisticsnetworks/data/ServerRackConfig`
- `me/almana/logisticsnetworks/data/NodeClipboardConfig`
- `me/almana/logisticsnetworks/Config`
- `me/almana/logisticsnetworks/client/ConfigScreenRegistrar`
- `me/almana/logisticsnetworks/client/screen/ModConfigScreen`
- `me/almana/logisticsnetworks/component/GeneralFilterConfig`
- `me/almana/logisticsnetworks/component/NbtFilterConfig`
- `me/almana/logisticsnetworks/component/NameFilterConfig`
- `me/almana/logisticsnetworks/component/DurabilityFilterConfig`
- `me/almana/logisticsnetworks/component/ModFilterConfig`
- `me/almana/logisticsnetworks/component/TagFilterConfig`
- `me/almana/logisticsnetworks/component/AmountFilterConfig`
- `me/almana/logisticsnetworks/component/SlotFilterConfig`
- `me/almana/logisticsnetworks/ClientConfig`

### entities
- `me/almana/logisticsnetworks/entity/NodeState`
- `me/almana/logisticsnetworks/entity/LogisticsNodeEntity`

### events
- `me/almana/logisticsnetworks/event/EventHandler`
- `me/almana/logisticsnetworks/network/GraphPayloadHandler`
- `me/almana/logisticsnetworks/network/ClientPayloadHandler`
- `me/almana/logisticsnetworks/network/ServerPayloadHandler`
- `me/almana/logisticsnetworks/integration/create/mixin/CreateMixinPlugin`
- `me/almana/logisticsnetworks/integration/create/mixin/ContraptionLifecycleMixin`
- `me/almana/logisticsnetworks/integration/create/mixin/ContraptionInteractionMixin`
- `me/almana/logisticsnetworks/integration/sable/mixin/SimulatedDisassemblyMixin`
- `me/almana/logisticsnetworks/integration/sable/mixin/SableAssemblyMixin`
- `me/almana/logisticsnetworks/integration/sable/mixin/SableMixinPlugin`
- `me/almana/logisticsnetworks/integration/ae2/AE2LinkHandler`
- `me/almana/logisticsnetworks/integration/storage/DirectStorageHandlers`
- `me/almana/logisticsnetworks/integration/storage/DirectFluidHandler`
- `me/almana/logisticsnetworks/integration/storage/DirectItemHandler`
- `me/almana/logisticsnetworks/integration/functionalstorage/mixin/DrawerInsertionMixin`
- `me/almana/logisticsnetworks/integration/buildinggadgets/mixin/GadgetCopyPasteMixin`
- `me/almana/logisticsnetworks/integration/buildinggadgets/mixin/BG2DataMixin`
- `me/almana/logisticsnetworks/integration/buildinggadgets/mixin/BuildingUtilsMixin`
- `me/almana/logisticsnetworks/integration/buildinggadgets/mixin/StatePosClientMixin`
- `me/almana/logisticsnetworks/integration/buildinggadgets/mixin/ServerTickHandlerMixin`
- `me/almana/logisticsnetworks/integration/buildinggadgets/mixin/GadgetCutPasteMixin`
- `me/almana/logisticsnetworks/integration/buildinggadgets/mixin/RenderBlockBEMixin`
- `me/almana/logisticsnetworks/integration/buildinggadgets/mixin/StatePosMixin`
- `me/almana/logisticsnetworks/integration/jei/NodeGhostIngredientHandler`
- `me/almana/logisticsnetworks/integration/jei/FilterGhostIngredientHandler`

### network
- `me/almana/logisticsnetworks/network/SyncQueuedNodePlacementPayload`
- `me/almana/logisticsnetworks/network/SetFilterEntrySlotMappingPayload`
- `me/almana/logisticsnetworks/network/GraphPayloadHandler`
- `me/almana/logisticsnetworks/network/SetFilterEntryTagPayload`
- `me/almana/logisticsnetworks/network/OpenFilterInSlotPayload`
- `me/almana/logisticsnetworks/network/AddNodeFilterItemPayload`
- `me/almana/logisticsnetworks/network/UpdateChannelPayload`
- `me/almana/logisticsnetworks/network/ReturnToComputerPayload`
- `me/almana/logisticsnetworks/network/RequestOpenNodeSettingsPayload`
- `me/almana/logisticsnetworks/network/DeleteNetworkPayload`
- `me/almana/logisticsnetworks/network/SetWrenchModePayload`
- `me/almana/logisticsnetworks/network/ResetGraphLayoutPayload`
- `me/almana/logisticsnetworks/network/SyncFilterScanResultPayload`
- `me/almana/logisticsnetworks/network/MoveGraphVertexPayload`
- `me/almana/logisticsnetworks/network/SyncStorageUpgradeCatalogPayload`
- `me/almana/logisticsnetworks/network/SyncChannelListPayload`
- `me/almana/logisticsnetworks/network/SyncNetworkExportPayload`
- `me/almana/logisticsnetworks/network/ToggleNetworkLabelHighlightPayload`
- `me/almana/logisticsnetworks/network/RenameNetworkPayload`
- `me/almana/logisticsnetworks/network/SetChannelNamePayload`
- `me/almana/logisticsnetworks/network/OpenNodeFilterPayload`
- `me/almana/logisticsnetworks/network/ToggleComputerPinnedNetworkPayload`
- `me/almana/logisticsnetworks/network/SyncNetworkGraphPayload`
- `me/almana/logisticsnetworks/network/InstallStorageUpgradePayload`
- `me/almana/logisticsnetworks/network/SetDefaultNodeVisibilityPayload`

### items
- `me/almana/logisticsnetworks/item/NodeUpgradeItem`
- `me/almana/logisticsnetworks/item/AmountFilterItem`
- `me/almana/logisticsnetworks/item/ModFilterItem`
- `me/almana/logisticsnetworks/item/WrenchItem`
- `me/almana/logisticsnetworks/item/BaseFilterItem`
- `me/almana/logisticsnetworks/item/NbtFilterItem`
- `me/almana/logisticsnetworks/item/NameFilterItem`
- `me/almana/logisticsnetworks/item/DurabilityFilterItem`
- `me/almana/logisticsnetworks/item/PatternSetterItem`
- `me/almana/logisticsnetworks/item/DimensionalUpgradeItem`
- `me/almana/logisticsnetworks/item/ArsSourceUpgradeItem`
- `me/almana/logisticsnetworks/item/TagFilterItem`
- `me/almana/logisticsnetworks/item/MekanismChemicalUpgradeItem`
- `me/almana/logisticsnetworks/item/NetworkUpgradeItem`
- `me/almana/logisticsnetworks/item/SlotFilterItem`
- `me/almana/logisticsnetworks/item/LogisticsNodeItem`

### commands
- `me/almana/logisticsnetworks/client/WrenchColorCommand`
- `me/almana/logisticsnetworks/command/LogisticsCommand`

### menus_screens
- `me/almana/logisticsnetworks/client/screen/WrenchColoursTab`
- `me/almana/logisticsnetworks/client/screen/ColorPicker`
- `me/almana/logisticsnetworks/client/screen/NodeScreen`
- `me/almana/logisticsnetworks/client/screen/StorageUpgradePicker`
- `me/almana/logisticsnetworks/client/screen/FlowMonitorPage`
- `me/almana/logisticsnetworks/client/screen/NodeEditorScreen`
- `me/almana/logisticsnetworks/client/screen/ComputerScreen`
- `me/almana/logisticsnetworks/client/screen/MassPlacementScreen`
- `me/almana/logisticsnetworks/client/screen/FlowResourceList`
- `me/almana/logisticsnetworks/client/screen/FilterTagCatalog`
- `me/almana/logisticsnetworks/client/screen/NodeGraphScreen`
- `me/almana/logisticsnetworks/client/screen/FlowHistory`
- `me/almana/logisticsnetworks/client/screen/ClipboardScreen`
- `me/almana/logisticsnetworks/client/screen/ConfirmationDialog`
- `me/almana/logisticsnetworks/client/screen/FlowChart`
- `me/almana/logisticsnetworks/client/screen/FlowSimpleTab`
- `me/almana/logisticsnetworks/client/screen/ServerRackScreen`
- `me/almana/logisticsnetworks/client/screen/WrenchModeScreen`
- `me/almana/logisticsnetworks/client/screen/NetworkSortMode`
- `me/almana/logisticsnetworks/client/screen/NodeGraphSession`
- `me/almana/logisticsnetworks/client/screen/NetworkEditor`
- `me/almana/logisticsnetworks/client/screen/FilterTagPicker`
- `me/almana/logisticsnetworks/client/screen/ModConfigScreen`
- `me/almana/logisticsnetworks/client/screen/FilterScreen`
- `me/almana/logisticsnetworks/client/screen/NodeTableSession`

### recipes
- `me/almana/logisticsnetworks/recipe/FilterCopyClearRecipe`

### blocks
- `me/almana/logisticsnetworks/block/ServerRackBlockEntity`
- `me/almana/logisticsnetworks/block/ComputerBlockEntity`
- `me/almana/logisticsnetworks/block/ComputerBlock`
- `me/almana/logisticsnetworks/block/TwoCellBlock`
- `me/almana/logisticsnetworks/block/ServerRackBlock`

### block_entities
- `me/almana/logisticsnetworks/block/ServerRackBlockEntity`
- `me/almana/logisticsnetworks/block/ComputerBlockEntity`

