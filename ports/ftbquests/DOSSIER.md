# Dossier: FTB Quests (`ftbquests`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ftb-quests-neoforge-2101.1.30.jar`
- **SHA-512:** `4e38fe5167004e386189483ff2018ce1910720f3068f082f616a25c8183101d7633fbe029cf85067d652e423c9317ef0e6774cdd73f4d9bc48e15e3b33e060d5`
- **Size:** 1,597,057 bytes
- **Loader:** neoforge | **Version:** 2101.1.30
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** FTB Team
- **URL:** https://github.com/FTBTeam/FTB-Mods-Issues/issues
- **Dependencies:** architectury, ftblibrary, ftbteams, ftbxmodcompat
- **Totals:** 473 classes, 10 blockstates, 14 item models, 761 en_us lang keys

## Description

Lets you easily create and play with quests

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/ftbquests/`**: `recipe`: 7, `loot_table`: 5, `tags`: 1
- **`data/minecraft/`**: `tags`: 4

## Asset Inventory (`assets/`)

- **`assets/ftbquests/`**: `textures`: 120, `models`: 20, `lang`: 11, `blockstates`: 10, `ftb_quests_theme.txt`: 1, `sidebar_buttons`: 1
- **`assets/minecraft/`**: `atlases`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 6
- `minecraft:crafting_shapeless`: 1

## Top Java Packages

- `dev.ftb.mods.ftbquests.net` (69 classes)
- `dev.ftb.mods.ftbquests.client.gui.quests` (67 classes)
- `dev.ftb.mods.ftbquests.client.gui` (59 classes)
- `dev.ftb.mods.ftbquests.quest` (34 classes)
- `dev.ftb.mods.ftbquests.quest.task` (27 classes)
- `dev.ftb.mods.ftbquests.quest.reward` (21 classes)
- `dev.ftb.mods.ftbquests.client` (18 classes)
- `dev.ftb.mods.ftbquests.events` (17 classes)
- `dev.ftb.mods.ftbquests.block.entity` (15 classes)
- `dev.ftb.mods.ftbquests.block.neoforge` (13 classes)
- `dev.ftb.mods.ftbquests.util` (12 classes)
- `dev.ftb.mods.ftbquests.quest.history.events` (11 classes)
- `dev.ftb.mods.ftbquests.quest.theme.selector` (11 classes)
- `dev.ftb.mods.ftbquests.item` (10 classes)
- `dev.ftb.mods.ftbquests.quest.theme.property` (10 classes)
- `dev.ftb.mods.ftbquests` (8 classes)
- `dev.ftb.mods.ftbquests.api` (8 classes)
- `dev.ftb.mods.ftbquests.block` (8 classes)
- `dev.ftb.mods.ftbquests.quest.loot` (6 classes)
- `dev.ftb.mods.ftbquests.client.config` (5 classes)

## Key Java Classes (Sample)

### events
- `dev/ftb/mods/ftbquests/FTBQuestsEventHandler`
- `dev/ftb/mods/ftbquests/api/event/CustomFilterDisplayItemsEvent`
- `dev/ftb/mods/ftbquests/client/FTBQuestsClientEventHandler`
- `dev/ftb/mods/ftbquests/client/neoforge/FTBQuestsClientEventHandlerImpl`
- `dev/ftb/mods/ftbquests/client/neoforge/ModelBakeEventHandler`
- `dev/ftb/mods/ftbquests/events/ClearFileCacheEvent`
- `dev/ftb/mods/ftbquests/events/CustomRewardEvent`
- `dev/ftb/mods/ftbquests/events/CustomTaskEvent`
- `dev/ftb/mods/ftbquests/events/ObjectCompletedEvent`
- `dev/ftb/mods/ftbquests/events/ObjectProgressEvent`
- `dev/ftb/mods/ftbquests/events/ObjectStartedEvent`
- `dev/ftb/mods/ftbquests/events/QuestProgressEventData`
- `dev/ftb/mods/ftbquests/events/ThemePropertyEvent`
- `dev/ftb/mods/ftbquests/events/package-info`
- `dev/ftb/mods/ftbquests/mixin/KeyMappingMixin`
- `dev/ftb/mods/ftbquests/mixin/ServerGamePacketListenerImplMixin`
- `dev/ftb/mods/ftbquests/net/FTBQuestsNetHandler`
- `dev/ftb/mods/ftbquests/quest/history/QuestBookEditEvent`
- `dev/ftb/mods/ftbquests/quest/history/events/CreateQuestObjects`
- `dev/ftb/mods/ftbquests/quest/history/events/DeleteQuestObjects`
- `dev/ftb/mods/ftbquests/quest/history/events/ModifyQuestObjects`
- `dev/ftb/mods/ftbquests/quest/history/events/MoveChapterAcrossGroup`
- `dev/ftb/mods/ftbquests/quest/history/events/MoveChapterGroup`
- `dev/ftb/mods/ftbquests/quest/history/events/MoveChapterWithinGroup`
- `dev/ftb/mods/ftbquests/quest/history/events/MoveItemWithinQuest`

### items
- `dev/ftb/mods/ftbquests/item/CustomIconItem`
- `dev/ftb/mods/ftbquests/item/LootCrateItem`
- `dev/ftb/mods/ftbquests/item/MissingItem`
- `dev/ftb/mods/ftbquests/item/QuestBarrierBlockItem`
- `dev/ftb/mods/ftbquests/item/QuestBookItem`
- `dev/ftb/mods/ftbquests/item/ScreenBlockItem`
- `dev/ftb/mods/ftbquests/item/StageBarrierBlockItem`
- `dev/ftb/mods/ftbquests/item/TaskScreenConfiguratorItem`
- `dev/ftb/mods/ftbquests/item/package-info`
- `dev/ftb/mods/ftbquests/registry/ModItems`

### blocks
- `dev/ftb/mods/ftbquests/block/DetectorBlock`
- `dev/ftb/mods/ftbquests/block/LootCrateOpenerBlock`
- `dev/ftb/mods/ftbquests/block/QuestBarrierBlock`
- `dev/ftb/mods/ftbquests/block/StageBarrierBlock`
- `dev/ftb/mods/ftbquests/block/TaskScreenBlock`
- `dev/ftb/mods/ftbquests/block/entity/BaseBarrierBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/DetectorBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/EditableBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/IEditable`
- `dev/ftb/mods/ftbquests/block/entity/ITaskScreen`
- `dev/ftb/mods/ftbquests/block/entity/LootCrateOpenerBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/QuestBarrierBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/StageBarrierBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/TaskScreenAuxBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/TaskScreenBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/package-info`
- `dev/ftb/mods/ftbquests/block/neoforge/LootCrateOpenerBlockImpl`
- `dev/ftb/mods/ftbquests/block/neoforge/NeoForgeLootCrateOpenerBlockEntity`
- `dev/ftb/mods/ftbquests/block/neoforge/NeoForgeQuestBarrierBlockEntity`
- `dev/ftb/mods/ftbquests/block/neoforge/NeoForgeStageBarrierBlockEntity`
- `dev/ftb/mods/ftbquests/block/neoforge/NeoForgeTaskScreenAuxBlockEntity`
- `dev/ftb/mods/ftbquests/block/neoforge/NeoForgeTaskScreenBlockEntity`
- `dev/ftb/mods/ftbquests/block/neoforge/QuestBarrierBlockImpl`
- `dev/ftb/mods/ftbquests/block/neoforge/StageBarrierBlockImpl`
- `dev/ftb/mods/ftbquests/block/neoforge/TaskScreenBlockImpl`

### block_entities
- `dev/ftb/mods/ftbquests/block/entity/BaseBarrierBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/DetectorBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/EditableBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/LootCrateOpenerBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/QuestBarrierBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/StageBarrierBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/TaskScreenAuxBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/TaskScreenBlockEntity`
- `dev/ftb/mods/ftbquests/block/neoforge/NeoForgeLootCrateOpenerBlockEntity`
- `dev/ftb/mods/ftbquests/block/neoforge/NeoForgeQuestBarrierBlockEntity`
- `dev/ftb/mods/ftbquests/block/neoforge/NeoForgeStageBarrierBlockEntity`
- `dev/ftb/mods/ftbquests/block/neoforge/NeoForgeTaskScreenAuxBlockEntity`
- `dev/ftb/mods/ftbquests/block/neoforge/NeoForgeTaskScreenBlockEntity`
- `dev/ftb/mods/ftbquests/registry/ModBlockEntityTypes`

### entities
- `dev/ftb/mods/ftbquests/block/entity/BaseBarrierBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/DetectorBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/EditableBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/IEditable`
- `dev/ftb/mods/ftbquests/block/entity/ITaskScreen`
- `dev/ftb/mods/ftbquests/block/entity/LootCrateOpenerBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/QuestBarrierBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/StageBarrierBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/TaskScreenAuxBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/TaskScreenBlockEntity`
- `dev/ftb/mods/ftbquests/block/entity/package-info`

### config
- `dev/ftb/mods/ftbquests/client/ConfigIconItemStack`
- `dev/ftb/mods/ftbquests/client/FTBQuestsClientConfig`
- `dev/ftb/mods/ftbquests/client/config/LocaleConfig`
- `dev/ftb/mods/ftbquests/client/config/LocaleValue`
- `dev/ftb/mods/ftbquests/client/config/VisualPresetsConfig`
- `dev/ftb/mods/ftbquests/client/gui/QuestsClientConfigScreen`
- `dev/ftb/mods/ftbquests/item/TaskScreenConfiguratorItem`
- `dev/ftb/mods/ftbquests/net/BlockConfigRequestMessage`
- `dev/ftb/mods/ftbquests/net/BlockConfigResponseMessage`
- `dev/ftb/mods/ftbquests/util/ConfigQuestObject`

### menus_screens
- `dev/ftb/mods/ftbquests/client/gui/ChangeChapterGroupScreen`
- `dev/ftb/mods/ftbquests/client/gui/ContextMenuBuilder`
- `dev/ftb/mods/ftbquests/client/gui/CustomToast`
- `dev/ftb/mods/ftbquests/client/gui/EditRewardTableScreen`
- `dev/ftb/mods/ftbquests/client/gui/EmergencyItemsScreen`
- `dev/ftb/mods/ftbquests/client/gui/FTBQuestsTheme`
- `dev/ftb/mods/ftbquests/client/gui/IRewardListenerScreen`
- `dev/ftb/mods/ftbquests/client/gui/ImageComponentWidget`
- `dev/ftb/mods/ftbquests/client/gui/MultilineTextEditorScreen`
- `dev/ftb/mods/ftbquests/client/gui/QuestFileChangelog`
- `dev/ftb/mods/ftbquests/client/gui/QuestObjectUpdateListener`
- `dev/ftb/mods/ftbquests/client/gui/QuestsClientConfigScreen`
- `dev/ftb/mods/ftbquests/client/gui/RewardKey`
- `dev/ftb/mods/ftbquests/client/gui/RewardNotificationsScreen`
- `dev/ftb/mods/ftbquests/client/gui/RewardSelectorScreen`
- `dev/ftb/mods/ftbquests/client/gui/RewardTablesScreen`
- `dev/ftb/mods/ftbquests/client/gui/RewardToast`
- `dev/ftb/mods/ftbquests/client/gui/SelectChoiceRewardScreen`
- `dev/ftb/mods/ftbquests/client/gui/SelectQuestObjectScreen`
- `dev/ftb/mods/ftbquests/client/gui/ToastQuestObject`
- `dev/ftb/mods/ftbquests/client/gui/VisualPresetsEditorScreen`
- `dev/ftb/mods/ftbquests/client/gui/package-info`
- `dev/ftb/mods/ftbquests/client/gui/quests/AddRewardButton`
- `dev/ftb/mods/ftbquests/client/gui/quests/AddTaskButton`
- `dev/ftb/mods/ftbquests/client/gui/quests/ChapterImageButton`

### commands
- `dev/ftb/mods/ftbquests/command/ChangeProgressArgument`
- `dev/ftb/mods/ftbquests/command/FTBQuestsCommands`
- `dev/ftb/mods/ftbquests/command/QuestObjectArgument`
- `dev/ftb/mods/ftbquests/quest/reward/CommandReward`

### network
- `dev/ftb/mods/ftbquests/mixin/ServerGamePacketListenerImplMixin`
- `dev/ftb/mods/ftbquests/net/SendChangeDescPacket`

