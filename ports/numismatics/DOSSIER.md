# Dossier: Create: Numismatics (`numismatics`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/CreateNumismatics-1.1.0+neoforge-mc1.21.1.jar`
- **SHA-512:** `f0a8e65828f4a36c500f4f2cad99dce89f4899711f3ebe4b8a691bf26a8be9ac8f83386507f87aaead712ab8c5f8a847cd06befb1927cb1f81de95f6cb6b7754`
- **Size:** 1,894,517 bytes
- **Loader:** neoforge | **Version:** 1.1.0+neoforge-mc1.21.1
- **License:** LGPL → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** IThundxr, Violet, Pink, Slimeist, Razziel
- **URL:** https://github.com/Layers-of-Railways/CreateNumismatics/issues
- **Dependencies:** create
- **Totals:** 410 classes, 7 blockstates, 62 item models, 277 en_us lang keys

## Description

A visually-pleasing and redstone-integrated Create-styled currency mod

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 1
- **`data/create/`**: `tags`: 2
- **`data/minecraft/`**: `tags`: 2
- **`data/numismatics/`**: `advancement`: 58, `recipe`: 54, `loot_table`: 7, `tags`: 6

## Asset Inventory (`assets/`)

- **`assets/minecraft/`**: `atlases`: 1, `font`: 1
- **`assets/numismatics/`**: `textures`: 121, `models`: 74, `lang`: 21, `ponder`: 11, `blockstates`: 7

## Recipe Types

- `minecraft:crafting_shaped`: 50
- `minecraft:crafting_shapeless`: 4

## Top Java Packages

- `dev.ithundxr.createnumismatics.content.bank` (31 classes)
- `dev.ithundxr.createnumismatics.registry` (26 classes)
- `dev.ithundxr.createnumismatics.content.backend` (20 classes)
- `dev.ithundxr.createnumismatics.mixin.client` (18 classes)
- `dev.ithundxr.createnumismatics.content.salepoint` (17 classes)
- `dev.ithundxr.createnumismatics.registry.packets` (14 classes)
- `dev.ithundxr.createnumismatics.content.coins` (12 classes)
- `dev.ithundxr.createnumismatics.content.depositor` (12 classes)
- `dev.ithundxr.createnumismatics.content.vendor` (11 classes)
- `dev.ithundxr.createnumismatics.util` (11 classes)
- `dev.ithundxr.createnumismatics.content.salepoint.states` (10 classes)
- `dev.ithundxr.createnumismatics.ponder.utils.elements` (10 classes)
- `dev.ithundxr.createnumismatics.content.backend.sub_authorization` (9 classes)
- `dev.ithundxr.createnumismatics.content.bank.blaze_banker` (9 classes)
- `dev.ithundxr.createnumismatics.config` (8 classes)
- `dev.ithundxr.createnumismatics.mixin_interfaces` (8 classes)
- `dev.ithundxr.createnumismatics.base.data.recipe` (7 classes)
- `dev.ithundxr.createnumismatics.mixin.client.dev_export` (7 classes)
- `dev.ithundxr.createnumismatics.neoforge.mixin` (7 classes)
- `dev.ithundxr.createnumismatics.registry.advancement` (7 classes)

## Key Java Classes (Sample)

### events
- `dev/ithundxr/createnumismatics/annotation/event/MultiLoaderEvent`
- `dev/ithundxr/createnumismatics/annotation/mixin/ConditionalMixin`
- `dev/ithundxr/createnumismatics/annotation/mixin/DevMixin`
- `dev/ithundxr/createnumismatics/annotation/mixin/StripFromRelease`
- `dev/ithundxr/createnumismatics/compat/jei/neoforge/GhostIngredientHandler`
- `dev/ithundxr/createnumismatics/content/coins/neoforge/DiscreteCoinBagItemHandler`
- `dev/ithundxr/createnumismatics/content/salepoint/containers/neoforge/InvalidatableWrappingItemBufferHandler`
- `dev/ithundxr/createnumismatics/events/ClientEvents`
- `dev/ithundxr/createnumismatics/events/CommonEvents`
- `dev/ithundxr/createnumismatics/events/neoforge/ClientEventsNeoForge`
- `dev/ithundxr/createnumismatics/events/neoforge/CommonEventsNeoForge`
- `dev/ithundxr/createnumismatics/handler/ConditionalMixinHandler`
- `dev/ithundxr/createnumismatics/mixin/MixinAbstractContainerMenu`
- `dev/ithundxr/createnumismatics/mixin/MixinServerPlayer`
- `dev/ithundxr/createnumismatics/mixin/client/AccessorAbstractContainerMenu`
- `dev/ithundxr/createnumismatics/mixin/client/AccessorAbstractContainerScreen`
- `dev/ithundxr/createnumismatics/mixin/client/AccessorInputWindowElement`
- `dev/ithundxr/createnumismatics/mixin/client/AccessorScreen`
- `dev/ithundxr/createnumismatics/mixin/client/MixinAllCreatePonderScenes`
- `dev/ithundxr/createnumismatics/mixin/client/MixinBogeyBlockEntityRenderer`
- `dev/ithundxr/createnumismatics/mixin/client/MixinChatScreen`
- `dev/ithundxr/createnumismatics/mixin/client/MixinInputWindowElement`
- `dev/ithundxr/createnumismatics/mixin/client/MixinLocalPlayer`
- `dev/ithundxr/createnumismatics/mixin/client/MixinPonderElementBase`
- `dev/ithundxr/createnumismatics/mixin/client/MixinPonderScene`

### blocks
- `dev/ithundxr/createnumismatics/base/block/ConditionalBreak`
- `dev/ithundxr/createnumismatics/base/block/NotifyFailedBreak`
- `dev/ithundxr/createnumismatics/registry/NumismaticsBlocks`

### block_entities
- `dev/ithundxr/createnumismatics/base/client/rendering/GuiBlockEntityRenderBuilder`
- `dev/ithundxr/createnumismatics/content/bank/blaze_banker/BlazeBankerBlockEntity`
- `dev/ithundxr/createnumismatics/content/depositor/AbstractDepositorBlockEntity`
- `dev/ithundxr/createnumismatics/content/depositor/AndesiteDepositorBlockEntity`
- `dev/ithundxr/createnumismatics/content/depositor/BrassDepositorBlockEntity`
- `dev/ithundxr/createnumismatics/content/salepoint/SalepointBlockEntity`
- `dev/ithundxr/createnumismatics/content/vendor/VendorBlockEntity`
- `dev/ithundxr/createnumismatics/mixin/client/MixinBogeyBlockEntityRenderer`
- `dev/ithundxr/createnumismatics/mixin/client/MixinStandardBogeyBlockEntity`
- `dev/ithundxr/createnumismatics/mixin_interfaces/StandardBogeyBlockEntity_Duck`
- `dev/ithundxr/createnumismatics/neoforge/capability_ducks/BrassDepositorBlockEntity_Duck`
- `dev/ithundxr/createnumismatics/neoforge/capability_ducks/SalepointBlockEntity_Duck`
- `dev/ithundxr/createnumismatics/neoforge/capability_ducks/VendorBlockEntity_Duck`
- `dev/ithundxr/createnumismatics/neoforge/mixin/PortableFluidInterfaceBlockEntityMixin`
- `dev/ithundxr/createnumismatics/neoforge/mixin/PortableItemInterfaceBlockEntityMixin`
- `dev/ithundxr/createnumismatics/neoforge/mixin/compat/PortableEnergyInterfaceBlockEntityMixin`
- `dev/ithundxr/createnumismatics/neoforge/mixin/self/BrassDepositorBlockEntityCapabilities`
- `dev/ithundxr/createnumismatics/neoforge/mixin/self/SalepointBlockEntityCapabilities`
- `dev/ithundxr/createnumismatics/neoforge/mixin/self/VendorBlockEntityCapabilities`
- `dev/ithundxr/createnumismatics/registry/packets/BlockEntityBehaviourConfigurationPacket`
- `dev/ithundxr/createnumismatics/registry/packets/NumismaticsBlockEntityConfigurationPacket`

### recipes
- `dev/ithundxr/createnumismatics/base/data/recipe/DyedRecipeList`
- `dev/ithundxr/createnumismatics/base/data/recipe/Ingredients`
- `dev/ithundxr/createnumismatics/base/data/recipe/NumismaticsStandardRecipeGen`

### items
- `dev/ithundxr/createnumismatics/base/item/DelegatingContainer`
- `dev/ithundxr/createnumismatics/base/item/DyedItemList`
- `dev/ithundxr/createnumismatics/base/item/DynamicContainer`
- `dev/ithundxr/createnumismatics/base/item/SingleCallbackContainer`
- `dev/ithundxr/createnumismatics/registry/NumismaticsItems`

### config
- `dev/ithundxr/createnumismatics/config/CClient`
- `dev/ithundxr/createnumismatics/config/CCommon`
- `dev/ithundxr/createnumismatics/config/CServer`
- `dev/ithundxr/createnumismatics/config/NumismaticsConfig`
- `dev/ithundxr/createnumismatics/config/neoforge/NumismaticsConfigImpl`
- `dev/ithundxr/createnumismatics/content/backend/behaviours/SliderStylePriceConfigurationPacket`
- `dev/ithundxr/createnumismatics/content/salepoint/SalepointConfigMenu`
- `dev/ithundxr/createnumismatics/content/salepoint/SalepointConfigScreen`
- `dev/ithundxr/createnumismatics/content/salepoint/widgets/SalepointEnergyConfigWidget`
- `dev/ithundxr/createnumismatics/content/salepoint/widgets/SalepointFluidConfigWidget`
- `dev/ithundxr/createnumismatics/content/salepoint/widgets/neoforge/SalepointFluidConfigWidgetImpl`
- `dev/ithundxr/createnumismatics/registry/packets/AndesiteDepositorConfigurationPacket`
- `dev/ithundxr/createnumismatics/registry/packets/BlockEntityBehaviourConfigurationPacket`
- `dev/ithundxr/createnumismatics/registry/packets/NumismaticsBlockEntityConfigurationPacket`
- `dev/ithundxr/createnumismatics/registry/packets/VendorConfigurationPacket`
- `dev/ithundxr/createnumismatics/registry/packets/sub_account/ConfigureSubAccountPacket`

### network
- `dev/ithundxr/createnumismatics/content/backend/behaviours/SliderStylePriceConfigurationPacket`
- `dev/ithundxr/createnumismatics/content/bank/blaze_banker/BlazeBankerEditPacket`
- `dev/ithundxr/createnumismatics/registry/NumismaticsPackets`
- `dev/ithundxr/createnumismatics/registry/packets/AndesiteDepositorConfigurationPacket`
- `dev/ithundxr/createnumismatics/registry/packets/BankAccountLabelPacket`
- `dev/ithundxr/createnumismatics/registry/packets/BlockEntityBehaviourConfigurationPacket`
- `dev/ithundxr/createnumismatics/registry/packets/GhostItemSubmitPacket`
- `dev/ithundxr/createnumismatics/registry/packets/NumismaticsBlockEntityConfigurationPacket`
- `dev/ithundxr/createnumismatics/registry/packets/OpenTrustListPacket`
- `dev/ithundxr/createnumismatics/registry/packets/SalepointCardPacket`
- `dev/ithundxr/createnumismatics/registry/packets/SalepointEnergyFilterPacket`
- `dev/ithundxr/createnumismatics/registry/packets/SalepointFluidFilterPacket`
- `dev/ithundxr/createnumismatics/registry/packets/SalepointPurchasePacket`
- `dev/ithundxr/createnumismatics/registry/packets/ScrollSlotPacket`
- `dev/ithundxr/createnumismatics/registry/packets/SetAdminModePacket`
- `dev/ithundxr/createnumismatics/registry/packets/VarIntContainerSetDataPacket`
- `dev/ithundxr/createnumismatics/registry/packets/VendorConfigurationPacket`
- `dev/ithundxr/createnumismatics/registry/packets/sub_account/AddSubAccountPacket`
- `dev/ithundxr/createnumismatics/registry/packets/sub_account/ConfigureSubAccountPacket`
- `dev/ithundxr/createnumismatics/registry/packets/sub_account/OpenSubAccountEditScreenPacket`
- `dev/ithundxr/createnumismatics/registry/packets/sub_account/OpenSubAccountsMenuPacket`
- `dev/ithundxr/createnumismatics/registry/packets/sub_account/RemoveSubAccountPacket`
- `dev/ithundxr/createnumismatics/registry/packets/sub_account/ResetSubAccountSpendingPacket`
- `dev/ithundxr/createnumismatics/registry/packets/sub_account/UpdateSubAccountsPacket`

### commands
- `dev/ithundxr/createnumismatics/registry/NumismaticsCommands`
- `dev/ithundxr/createnumismatics/registry/commands/DeductCommand`
- `dev/ithundxr/createnumismatics/registry/commands/PayAllCommand`
- `dev/ithundxr/createnumismatics/registry/commands/PayCommand`
- `dev/ithundxr/createnumismatics/registry/commands/ReloadCommandsCommand`
- `dev/ithundxr/createnumismatics/registry/commands/ToggleAdminModeCommand`
- `dev/ithundxr/createnumismatics/registry/commands/UtilCommand`
- `dev/ithundxr/createnumismatics/registry/commands/ViewCommand`
- `dev/ithundxr/createnumismatics/registry/commands/arguments/EnumArgument`

