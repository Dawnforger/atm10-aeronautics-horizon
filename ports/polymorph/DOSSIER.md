# Dossier: Polymorph (`polymorph`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/polymorph-neoforge-1.1.0+1.21.1.jar`
- **SHA-512:** `37358e19d8f251b7d435ea5198eded7b1361e90d5728e11fcb15aeb55786f4ee10fd8fecd14b11f34a99bd92aea01a9977c0dbc46ab6bb07af61a6c89455b6ff`
- **Size:** 174,972 bytes
- **Loader:** neoforge | **Version:** 1.1.0+1.21.1
- **License:** LGPL-3.0-or-later → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Illusive Soulworks
- **URL:** https://github.com/illusivesoulworks/polymorph
- **Dependencies:** none
- **Totals:** 98 classes, 0 blockstates, 0 item models, 3 en_us lang keys

## Description

No more recipe conflicts! Adds an option to choose the crafting result if more than one is available.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Asset Inventory (`assets/`)

- **`assets/polymorph/`**: `lang`: 16, `textures`: 6

## Top Java Packages

- `com.illusivesoulworks.polymorph.mixin.core` (16 classes)
- `com.illusivesoulworks.polymorph.common.capability` (9 classes)
- `com.illusivesoulworks.polymorph.common` (6 classes)
- `com.illusivesoulworks.polymorph.common.network.server` (6 classes)
- `com.illusivesoulworks.polymorph.server.wrapper` (4 classes)
- `com.illusivesoulworks.polymorph.api.client.base` (4 classes)
- `com.illusivesoulworks.polymorph.api.common.base` (4 classes)
- `com.illusivesoulworks.polymorph.client` (4 classes)
- `com.illusivesoulworks.polymorph.platform` (4 classes)
- `com.illusivesoulworks.polymorph.common.integration` (4 classes)
- `com.illusivesoulworks.polymorph` (3 classes)
- `com.illusivesoulworks.polymorph.api` (3 classes)
- `com.illusivesoulworks.polymorph.api.client.widgets` (3 classes)
- `com.illusivesoulworks.polymorph.api.client.widgets.children` (3 classes)
- `com.illusivesoulworks.polymorph.api.common.capability` (3 classes)
- `com.illusivesoulworks.polymorph.platform.services` (3 classes)
- `com.illusivesoulworks.polymorph.common.network` (3 classes)
- `com.illusivesoulworks.polymorph.common.network.client` (3 classes)
- `com.illusivesoulworks.polymorph.mixin.integration.jei` (2 classes)
- `com.illusivesoulworks.polymorph.api.client` (2 classes)

## Key Java Classes (Sample)

### events
- `com/illusivesoulworks/polymorph/mixin/IntegratedMixinPlugin`
- `com/illusivesoulworks/polymorph/mixin/integration/roughlyenoughitems/MixinInternalWidgets`
- `com/illusivesoulworks/polymorph/mixin/integration/emi/MixinEmiRecipeFiller`
- `com/illusivesoulworks/polymorph/mixin/integration/jei/MixinRecipeTransferUtil`
- `com/illusivesoulworks/polymorph/mixin/integration/jei/MixinPacketRecipeTransfer`
- `com/illusivesoulworks/polymorph/mixin/integration/fastbench/MixinFastBenchUtil`
- `com/illusivesoulworks/polymorph/mixin/core/AccessorAbstractFurnaceBlockEntity`
- `com/illusivesoulworks/polymorph/mixin/core/MixinSmithingMenu`
- `com/illusivesoulworks/polymorph/mixin/core/AccessorCraftingMenu`
- `com/illusivesoulworks/polymorph/mixin/core/MixinPolymorphWidgets`
- `com/illusivesoulworks/polymorph/mixin/core/MixinCraftingMenu`
- `com/illusivesoulworks/polymorph/mixin/core/MixinCrafterMenu`
- `com/illusivesoulworks/polymorph/mixin/core/MixinRecipeCache`
- `com/illusivesoulworks/polymorph/mixin/core/MixinServerLevel`
- `com/illusivesoulworks/polymorph/mixin/core/AccessorSmithingScreen`
- `com/illusivesoulworks/polymorph/mixin/core/AccessorSmithingTrimRecipe`
- `com/illusivesoulworks/polymorph/mixin/core/AccessorCrafterMenu`
- `com/illusivesoulworks/polymorph/mixin/core/MixinPolymorphApi`
- `com/illusivesoulworks/polymorph/mixin/core/MixinLevelChunk`
- `com/illusivesoulworks/polymorph/mixin/core/AccessorSmithingTransformRecipe`
- `com/illusivesoulworks/polymorph/mixin/core/AccessorInventoryMenu`
- `com/illusivesoulworks/polymorph/mixin/core/MixinRecipeManager`
- `com/illusivesoulworks/polymorph/client/PolymorphClientEvents`
- `com/illusivesoulworks/polymorph/client/ClientEventsListener`
- `com/illusivesoulworks/polymorph/common/PolymorphCommonEvents`

### network
- `com/illusivesoulworks/polymorph/mixin/integration/jei/MixinPacketRecipeTransfer`
- `com/illusivesoulworks/polymorph/common/network/ClientPayloadHandler`
- `com/illusivesoulworks/polymorph/common/network/server/SPacketRecipeHandshake`
- `com/illusivesoulworks/polymorph/common/network/server/SPacketHighlightRecipe`
- `com/illusivesoulworks/polymorph/common/network/server/SPacketRecipesList`
- `com/illusivesoulworks/polymorph/common/network/server/SPacketUpdatePreview`
- `com/illusivesoulworks/polymorph/common/network/server/SPacketPlayerRecipeSync`
- `com/illusivesoulworks/polymorph/common/network/server/ClientPacketHandler`
- `com/illusivesoulworks/polymorph/common/network/PolymorphNeoForgePacketDistributor`
- `com/illusivesoulworks/polymorph/common/network/client/CPacketPersistentRecipeSelection`
- `com/illusivesoulworks/polymorph/common/network/client/CPacketPlayerRecipeSelection`
- `com/illusivesoulworks/polymorph/common/network/client/CPacketBlockEntityListener`
- `com/illusivesoulworks/polymorph/common/network/ServerPayloadHandler`

### block_entities
- `com/illusivesoulworks/polymorph/mixin/core/AccessorAbstractFurnaceBlockEntity`
- `com/illusivesoulworks/polymorph/api/common/capability/IBlockEntityRecipeData`
- `com/illusivesoulworks/polymorph/common/util/BlockEntityTicker`
- `com/illusivesoulworks/polymorph/common/capability/AbstractBlockEntityRecipeData`
- `com/illusivesoulworks/polymorph/common/network/client/CPacketBlockEntityListener`

### commands
- `com/illusivesoulworks/polymorph/server/PolymorphCommands`

