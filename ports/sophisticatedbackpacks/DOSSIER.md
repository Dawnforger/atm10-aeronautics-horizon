# Dossier: Sophisticated Backpacks (`sophisticatedbackpacks`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/sophisticatedbackpacks-1.21.1-3.26.17.2232.jar`
- **SHA-512:** `1f743fe07ea72fc655dfdb5cbfdf706cbb49b308adf287c5b0003459a0b98af61104ebec20d2fb9f7692e4ad4b9de3e1a1418b3546ff543f8c08d77b78436288`
- **Size:** 1,256,227 bytes
- **Loader:** neoforge | **Version:** 3.26.17
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** P3pp3rF1y, Ridanisaurus
- **URL:** https://www.curseforge.com/minecraft/mc-mods/sophisticated-backpacks
- **Dependencies:** sophisticatedcore
- **Totals:** 380 classes, 6 blockstates, 79 item models, 407 en_us lang keys

## Description

Fancy and functional backpacks.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/accessories/`**: `tags`: 1
- **`data/carryon/`**: `tags`: 1
- **`data/curios/`**: `tags`: 1
- **`data/neoforge/`**: `loot_modifiers`: 1
- **`data/sophisticatedbackpacks/`**: `recipe`: 85, `advancement`: 84, `registry`: 45, `loot_table`: 15, `loot_modifiers`: 9, `curios`: 1, `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/sophisticatedbackpacks/`**: `models`: 97, `textures`: 93, `lang`: 17, `blockstates`: 6

## Recipe Types

- `minecraft:crafting_shaped`: 55
- `sophisticatedcore:upgrade_next_tier`: 22
- `sophisticatedbackpacks:backpack_upgrade`: 5
- `sophisticatedbackpacks:backpack_dye`: 1
- `sophisticatedbackpacks:basic_backpack`: 1
- `sophisticatedbackpacks:smithing_backpack_upgrade`: 1

## Top Java Packages

- `net.p3pp3rf1y.sophisticatedbackpacks.backpack` (32 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.backpack.wrapper` (27 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.registry.tool` (25 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.client.render` (22 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.network` (15 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.common.gui` (15 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.upgrades.mobcatcher` (15 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.data` (14 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.command` (14 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.upgrades.deposit` (14 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks` (13 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.upgrades.inception` (13 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.upgrades.refill` (12 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.api` (10 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.upgrades.anvil` (10 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.upgrades.smithing` (10 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.init` (9 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.crafting` (9 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.compat.recipeviewers.common` (9 classes)
- `net.p3pp3rf1y.sophisticatedbackpacks.util` (8 classes)

## Key Java Classes (Sample)

### config
- `net/p3pp3rf1y/sophisticatedbackpacks/Config`
- `net/p3pp3rf1y/sophisticatedbackpacks/upgrades/mobcatcher/MobCatcherUpgradeConfig`

### blocks
- `net/p3pp3rf1y/sophisticatedbackpacks/init/ModBlocks`

### items
- `net/p3pp3rf1y/sophisticatedbackpacks/init/ModItems`

### network
- `net/p3pp3rf1y/sophisticatedbackpacks/network/MobCatcherReleasePayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/BackpackOpenPayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/UpgradeTogglePayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/BackpackContentsPayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/BlockPickPayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/EntityToolSwapPayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/RequestBackpackInventoryContentsPayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/BlockToolSwapPayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/SyncClientInfoPayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/InventoryInteractionPayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/BackpackClosePayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/AnotherPlayerBackpackOpenPayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/RequestPlayerSettingsPayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/package-info`
- `net/p3pp3rf1y/sophisticatedbackpacks/network/MobCatcherCaptureEffectPayload`
- `net/p3pp3rf1y/sophisticatedbackpacks/init/ModPayloads`

### block_entities
- `net/p3pp3rf1y/sophisticatedbackpacks/client/render/BackpackBlockEntityRenderer`
- `net/p3pp3rf1y/sophisticatedbackpacks/backpack/BackpackBlockEntity`

### events
- `net/p3pp3rf1y/sophisticatedbackpacks/client/KeybindHandler`
- `net/p3pp3rf1y/sophisticatedbackpacks/client/ClientEventHandler`
- `net/p3pp3rf1y/sophisticatedbackpacks/mixin/MobAccessor`
- `net/p3pp3rf1y/sophisticatedbackpacks/mixin/package-info`
- `net/p3pp3rf1y/sophisticatedbackpacks/backpack/wrapper/InventoryModificationHandler`
- `net/p3pp3rf1y/sophisticatedbackpacks/backpack/wrapper/BackpackFluidHandler`
- `net/p3pp3rf1y/sophisticatedbackpacks/backpack/wrapper/BackpackInventoryHandler`
- `net/p3pp3rf1y/sophisticatedbackpacks/backpack/wrapper/BackpackSettingsHandler`
- `net/p3pp3rf1y/sophisticatedbackpacks/api/IFluidHandlerWrapperUpgrade`
- `net/p3pp3rf1y/sophisticatedbackpacks/api/IItemHandlerInteractionUpgrade`
- `net/p3pp3rf1y/sophisticatedbackpacks/util/PlayerInventoryHandler`
- `net/p3pp3rf1y/sophisticatedbackpacks/common/EntityBackpackAdditionHandler`
- `net/p3pp3rf1y/sophisticatedbackpacks/common/CommonEventHandler`
- `net/p3pp3rf1y/sophisticatedbackpacks/upgrades/inception/InceptionInventoryHandler`
- `net/p3pp3rf1y/sophisticatedbackpacks/upgrades/inception/InceptionFluidHandler`
- `net/p3pp3rf1y/sophisticatedbackpacks/upgrades/inception/SubBackpacksHandler`
- `net/p3pp3rf1y/sophisticatedbackpacks/upgrades/inception/InceptionHandler`
- `net/p3pp3rf1y/sophisticatedbackpacks/upgrades/mobcatcher/MobCatcherHandler`

### menus_screens
- `net/p3pp3rf1y/sophisticatedbackpacks/client/gui/BackpackItemDisplaySettingsPreviewProvider`
- `net/p3pp3rf1y/sophisticatedbackpacks/client/gui/BackpackScreen`
- `net/p3pp3rf1y/sophisticatedbackpacks/client/gui/IBackpackScreen`
- `net/p3pp3rf1y/sophisticatedbackpacks/client/gui/BackpackSettingsScreen`
- `net/p3pp3rf1y/sophisticatedbackpacks/client/gui/SBPTranslationHelper`
- `net/p3pp3rf1y/sophisticatedbackpacks/client/gui/SBPButtonDefinitions`
- `net/p3pp3rf1y/sophisticatedbackpacks/client/gui/package-info`
- `net/p3pp3rf1y/sophisticatedbackpacks/common/gui/IContextAwareContainer`
- `net/p3pp3rf1y/sophisticatedbackpacks/common/gui/BackpackContext`
- `net/p3pp3rf1y/sophisticatedbackpacks/common/gui/BackpackSettingsContainerMenu`
- `net/p3pp3rf1y/sophisticatedbackpacks/common/gui/BackpackContainer`
- `net/p3pp3rf1y/sophisticatedbackpacks/common/gui/package-info`

### commands
- `net/p3pp3rf1y/sophisticatedbackpacks/command/BackpackUpgradeItemArgumentType`
- `net/p3pp3rf1y/sophisticatedbackpacks/command/TemplateCommand`
- `net/p3pp3rf1y/sophisticatedbackpacks/command/BackpackItemArgumentType`
- `net/p3pp3rf1y/sophisticatedbackpacks/command/RemoveNonPlayerCommand`
- `net/p3pp3rf1y/sophisticatedbackpacks/command/DynamicCommand`
- `net/p3pp3rf1y/sophisticatedbackpacks/command/ListCommand`
- `net/p3pp3rf1y/sophisticatedbackpacks/command/GiveCommand`
- `net/p3pp3rf1y/sophisticatedbackpacks/command/SBPCommand`
- `net/p3pp3rf1y/sophisticatedbackpacks/command/BackpackTemplateArgumentType`
- `net/p3pp3rf1y/sophisticatedbackpacks/command/BackpackUUIDArgumentType`
- `net/p3pp3rf1y/sophisticatedbackpacks/command/BackpackPlayerArgumentType`

