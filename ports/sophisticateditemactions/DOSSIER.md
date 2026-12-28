# Dossier: Sophisticated Item Actions (`sophisticateditemactions`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/sophisticateditemactions-1.21.1-0.5.18.441.jar`
- **SHA-512:** `d9b4e07e82b5213c5a9ca65704e43b2b1c9a2aac8daf31cb518cd687adc6ab07a09600adefa773f53f9d2c926b9a59682a0c9b480621828175f63887d312c8b0`
- **Size:** 423,059 bytes
- **Loader:** neoforge | **Version:** 0.5.18
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** P3pp3rF1y
- **URL:** https://www.curseforge.com/minecraft/mc-mods/sophisticated-item-actions
- **Dependencies:** ae2, jei, refinedstorage, sophisticatedbackpacks, sophisticatedcore, sophisticatedstorageinmotion
- **Totals:** 176 classes, 0 blockstates, 0 item models, 48 en_us lang keys

## Description

Highlight nearby inventories containing an item, and restock items from or deposit items to them directly from your inventory.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Asset Inventory (`assets/`)

- **`assets/sophisticateditemactions/`**: `lang`: 6, `textures`: 3

## Top Java Packages

- `net.p3pp3rf1y.sophisticateditemactions.common` (36 classes)
- `net.p3pp3rf1y.sophisticateditemactions.client` (13 classes)
- `net.p3pp3rf1y.sophisticateditemactions.network` (12 classes)
- `net.p3pp3rf1y.sophisticateditemactions.compat.create` (12 classes)
- `net.p3pp3rf1y.sophisticateditemactions.client.discovery` (11 classes)
- `net.p3pp3rf1y.sophisticateditemactions.compat.refinedstorage` (10 classes)
- `net.p3pp3rf1y.sophisticateditemactions.compat.ae2` (9 classes)
- `net.p3pp3rf1y.sophisticateditemactions.compat.sophisticatedstorage` (8 classes)
- `net.p3pp3rf1y.sophisticateditemactions.compat.recipeviewers.rei` (7 classes)
- `net.p3pp3rf1y.sophisticateditemactions.compat.recipeviewers.jei` (7 classes)
- `net.p3pp3rf1y.sophisticateditemactions` (6 classes)
- `net.p3pp3rf1y.sophisticateditemactions.client.render` (6 classes)
- `net.p3pp3rf1y.sophisticateditemactions.client.gui` (6 classes)
- `net.p3pp3rf1y.sophisticateditemactions.compat.recipeviewers.emi` (6 classes)
- `net.p3pp3rf1y.sophisticateditemactions.compat.sophisticatedbackpacks` (6 classes)
- `net.p3pp3rf1y.sophisticateditemactions.compat.sable` (5 classes)
- `net.p3pp3rf1y.sophisticateditemactions.compat.sophisticatedstorageinmotion` (5 classes)
- `net.p3pp3rf1y.sophisticateditemactions.init` (3 classes)
- `net.p3pp3rf1y.sophisticateditemactions.mixin` (3 classes)
- `net.p3pp3rf1y.sophisticateditemactions.compat.ftblibrary` (3 classes)

## Key Java Classes (Sample)

### network
- `net/p3pp3rf1y/sophisticateditemactions/network/SyncRenderedBlockHighlightsPayload`
- `net/p3pp3rf1y/sophisticateditemactions/network/RequestItemHighlightsPayload`
- `net/p3pp3rf1y/sophisticateditemactions/network/SyncItemTransfersPayload`
- `net/p3pp3rf1y/sophisticateditemactions/network/RestockRegisteredRecipePayload`
- `net/p3pp3rf1y/sophisticateditemactions/network/RestockAlternativeItemsPayload`
- `net/p3pp3rf1y/sophisticateditemactions/network/DepositItemsPayload`
- `net/p3pp3rf1y/sophisticateditemactions/network/SyncHighlightDirectionsPayload`
- `net/p3pp3rf1y/sophisticateditemactions/network/RestockItemsPayload`
- `net/p3pp3rf1y/sophisticateditemactions/network/RestockRecipeItemsPayload`
- `net/p3pp3rf1y/sophisticateditemactions/network/SyncRenderedEntityBlockHighlightsPayload`
- `net/p3pp3rf1y/sophisticateditemactions/network/SyncEntityHighlightsPayload`
- `net/p3pp3rf1y/sophisticateditemactions/network/package-info`
- `net/p3pp3rf1y/sophisticateditemactions/init/ModPayloads`
- `net/p3pp3rf1y/sophisticateditemactions/common/IItemActionPayloadHandler`

### config
- `net/p3pp3rf1y/sophisticateditemactions/Config`

### events
- `net/p3pp3rf1y/sophisticateditemactions/client/ClientEventHandler`
- `net/p3pp3rf1y/sophisticateditemactions/mixin/AccessorAbstractPortableGridBlockEntity`
- `net/p3pp3rf1y/sophisticateditemactions/mixin/AccessorAbstractGridBlockEntity`
- `net/p3pp3rf1y/sophisticateditemactions/mixin/package-info`
- `net/p3pp3rf1y/sophisticateditemactions/compat/create/ContraptionStorageItemActionHandler`
- `net/p3pp3rf1y/sophisticateditemactions/compat/create/ItemVaultItemActionHandler`
- `net/p3pp3rf1y/sophisticateditemactions/compat/refinedstorage/RefinedStoragePortableGridItemActionHandler`
- `net/p3pp3rf1y/sophisticateditemactions/compat/refinedstorage/RefinedStorageTerminalItemActionHandler`
- `net/p3pp3rf1y/sophisticateditemactions/compat/ae2/AppliedEnergistics2TerminalItemActionHandler`
- `net/p3pp3rf1y/sophisticateditemactions/compat/ae2/AppliedEnergistics2MEChestItemActionHandler`
- `net/p3pp3rf1y/sophisticateditemactions/compat/sophisticatedstorageinmotion/MovingStorageItemActionHandler`
- `net/p3pp3rf1y/sophisticateditemactions/compat/sophisticatedstorage/StorageIOItemActionHandler`
- `net/p3pp3rf1y/sophisticateditemactions/compat/sophisticatedstorage/ControllableStorageItemActionHandler`
- `net/p3pp3rf1y/sophisticateditemactions/compat/sophisticatedbackpacks/BackpackItemTransferHandler`
- `net/p3pp3rf1y/sophisticateditemactions/common/IBlockItemActionHandler`
- `net/p3pp3rf1y/sophisticateditemactions/common/IRestockHandler`
- `net/p3pp3rf1y/sophisticateditemactions/common/ItemTransferHandler`
- `net/p3pp3rf1y/sophisticateditemactions/common/IEntityItemActionHandler`
- `net/p3pp3rf1y/sophisticateditemactions/common/ControllerItemActionHandler`
- `net/p3pp3rf1y/sophisticateditemactions/common/IDepositHandler`
- `net/p3pp3rf1y/sophisticateditemactions/common/IBlockEntityItemActionHandler`
- `net/p3pp3rf1y/sophisticateditemactions/common/ItemActionHandlerRegistry`
- `net/p3pp3rf1y/sophisticateditemactions/common/HighlightHandler`
- `net/p3pp3rf1y/sophisticateditemactions/common/IItemActionPayloadHandler`
- `net/p3pp3rf1y/sophisticateditemactions/common/StorageItemHandlerTarget`

### menus_screens
- `net/p3pp3rf1y/sophisticateditemactions/client/gui/ItemActionsTranslationHelper`
- `net/p3pp3rf1y/sophisticateditemactions/client/gui/HighlightDirectionOverlay`
- `net/p3pp3rf1y/sophisticateditemactions/client/gui/package-info`

### block_entities
- `net/p3pp3rf1y/sophisticateditemactions/mixin/AccessorAbstractPortableGridBlockEntity`
- `net/p3pp3rf1y/sophisticateditemactions/mixin/AccessorAbstractGridBlockEntity`
- `net/p3pp3rf1y/sophisticateditemactions/common/IBlockEntityItemActionHandler`

