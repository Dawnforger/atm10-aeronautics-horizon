# Dossier: XyCraft Core (`xycraft_core`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/xycraft_core-0.7.53-all.jar`
- **SHA-512:** `745676905fa84c980cf0840e05ea9cfd0d957bd6cb213d6a815a67ace255682d5ef30d73e6e0e50372ff9dad134193d0efc23cc4e285e2ecaffb03e67ccd2cac`
- **Size:** 2,327,963 bytes
- **Loader:** neoforge | **Version:** 0.7.53
- **License:** All rights reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** Soaryn
- **URL:** https://github.com/Soaryn/XyCraftTracker/issues
- **Dependencies:** none
- **Totals:** 517 classes, 0 blockstates, 1 item models, 106 en_us lang keys

## Description

Foundational component to XyCraft. Provides a majority of the backend as well as a Texture loader for Connected Textures for others to use.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 3
- **`data/xycraft/`**: `tags`: 2

## Asset Inventory (`assets/`)

- **`assets/minecraft/`**: `atlases`: 1
- **`assets/xycraft_core/`**: `textures`: 36, `shaders`: 9, `lang`: 1, `models`: 1, `settings`: 1

## Top Java Packages

- `tv.soaryn.xycraft.core.content` (38 classes)
- `tv.soaryn.xycraft.core.utils.serialization` (33 classes)
- `tv.soaryn.xycraft.core.utils` (27 classes)
- `tv.soaryn.xycraft.core.content.blocks` (24 classes)
- `tv.soaryn.xycraft.api.content.capabilities` (19 classes)
- `tv.soaryn.xycraft.core.content.registries` (18 classes)
- `tv.soaryn.xycraft.core.ui` (17 classes)
- `tv.soaryn.xycraft.api.content.pipes` (14 classes)
- `tv.soaryn.xycraft.core.content.capabilities` (14 classes)
- `tv.soaryn.xycraft.core.content.recipe` (14 classes)
- `tv.soaryn.xycraft.core.datagen` (14 classes)
- `tv.soaryn.xycraft.core.network` (13 classes)
- `tv.soaryn.xycraft.core.utils.handlers` (12 classes)
- `tv.soaryn.xycraft.core.utils.rules` (12 classes)
- `tv.soaryn.xycraft.core.container` (11 classes)
- `tv.soaryn.xycraft.core.content.blocks.prototype` (11 classes)
- `tv.soaryn.xycraft.core.content.systems` (10 classes)
- `tv.soaryn.xycraft.api.content.capabilities.modular` (9 classes)
- `tv.soaryn.xycraft.core.container.item` (9 classes)
- `tv.soaryn.xycraft.core.container.resource` (9 classes)

## Key Java Classes (Sample)

### events
- `tv/soaryn/xycraft/api/client/render/texture/ConnectedTextureHandler`
- `tv/soaryn/xycraft/api/client/render/texture/IConnectedTextureHandler`
- `tv/soaryn/xycraft/api/content/capabilities/HandlerAction`
- `tv/soaryn/xycraft/api/content/capabilities/IGrowHandler`
- `tv/soaryn/xycraft/api/content/capabilities/IHeatHandler`
- `tv/soaryn/xycraft/api/content/capabilities/IInfoHandler`
- `tv/soaryn/xycraft/api/content/capabilities/ITotemDeathHandler`
- `tv/soaryn/xycraft/api/content/capabilities/IWrenchHandler`
- `tv/soaryn/xycraft/api/content/capabilities/IXynergyHandler`
- `tv/soaryn/xycraft/core/container/energy/EnergyContainerToHandlerAdapter`
- `tv/soaryn/xycraft/core/container/item/ItemContainerToItemHandlerAdapter`
- `tv/soaryn/xycraft/core/container/item/ItemHandlerToItemContainerAdapter`
- `tv/soaryn/xycraft/core/container/item2/ItemHandlerToContainerAdapter`
- `tv/soaryn/xycraft/core/container/resource/ResourceContainerToHandlerAdapter`
- `tv/soaryn/xycraft/core/content/blocks/IFluidSpreadPreventer`
- `tv/soaryn/xycraft/core/content/items/EnergyHandlerItemStack`
- `tv/soaryn/xycraft/core/event/BlockOnPlacedEvent`
- `tv/soaryn/xycraft/core/event/BlockOnRemoveEvent`
- `tv/soaryn/xycraft/core/event/ItemEntityTickEvent`
- `tv/soaryn/xycraft/core/mixins/BlockBehaviourEventMixin`
- `tv/soaryn/xycraft/core/mixins/CreativeInventoryFocusMixin`
- `tv/soaryn/xycraft/core/mixins/DirtFeature`
- `tv/soaryn/xycraft/core/mixins/FarmHydrationMixin`
- `tv/soaryn/xycraft/core/mixins/FlowingFluidMixin`
- `tv/soaryn/xycraft/core/mixins/ItemEntityTickMixin`

### config
- `tv/soaryn/xycraft/core/config/CoreClientConfig`
- `tv/soaryn/xycraft/core/config/CoreServerConfig`
- `tv/soaryn/xycraft/core/config/EnergyParadigm`
- `tv/soaryn/xycraft/core/config/XyConfig`
- `tv/soaryn/xycraft/core/ui/ConfigScreen`

### menus_screens
- `tv/soaryn/xycraft/core/container/ContainerAttachmentTest`
- `tv/soaryn/xycraft/core/container/RecordEnergyContainer`
- `tv/soaryn/xycraft/core/container/RecordFluidContainer`
- `tv/soaryn/xycraft/core/container/RecordItemContainer`
- `tv/soaryn/xycraft/core/container/SimpleEnergyContainer`
- `tv/soaryn/xycraft/core/container/SimpleResourceFluidContainer`
- `tv/soaryn/xycraft/core/container/SimpleResourceItemContainer`
- `tv/soaryn/xycraft/core/container/energy/EnergyContainer`
- `tv/soaryn/xycraft/core/container/energy/EnergyContainerSlice`
- `tv/soaryn/xycraft/core/container/energy/EnergyContainerToHandlerAdapter`
- `tv/soaryn/xycraft/core/container/fluid/FluidTankProxy`
- `tv/soaryn/xycraft/core/container/item/ContainerToItemContainerAdapter`
- `tv/soaryn/xycraft/core/container/item/ItemContainer`
- `tv/soaryn/xycraft/core/container/item/ItemContainerSlice`
- `tv/soaryn/xycraft/core/container/item/ItemContainerToContainerAdapter`
- `tv/soaryn/xycraft/core/container/item/ItemContainerToItemHandlerAdapter`
- `tv/soaryn/xycraft/core/container/item/ItemHandlerToItemContainerAdapter`
- `tv/soaryn/xycraft/core/container/item/SimpleItemContainer`
- `tv/soaryn/xycraft/core/container/item2/ItemContainerToVanillaAdapter`
- `tv/soaryn/xycraft/core/container/item2/ItemHandlerToContainerAdapter`
- `tv/soaryn/xycraft/core/container/item2/VanillaToItemContainerAdapter`
- `tv/soaryn/xycraft/core/container/resource/IResourceContainer`
- `tv/soaryn/xycraft/core/container/resource/MutableResourceStack`
- `tv/soaryn/xycraft/core/container/resource/ResourceContainerSlice`
- `tv/soaryn/xycraft/core/container/resource/ResourceContainerToHandlerAdapter`

### items
- `tv/soaryn/xycraft/core/container/item/ContainerToItemContainerAdapter`
- `tv/soaryn/xycraft/core/container/item/ItemContainer`
- `tv/soaryn/xycraft/core/container/item/ItemContainerSlice`
- `tv/soaryn/xycraft/core/container/item/ItemContainerToContainerAdapter`
- `tv/soaryn/xycraft/core/container/item/ItemContainerToItemHandlerAdapter`
- `tv/soaryn/xycraft/core/container/item/ItemHandlerToItemContainerAdapter`
- `tv/soaryn/xycraft/core/container/item/SimpleItemContainer`

### blocks

### block_entities
- `tv/soaryn/xycraft/core/content/blocks/ICapabilityCleanupBlockEntity`
- `tv/soaryn/xycraft/core/content/blocks/XyBlockEntity`

### commands
- `tv/soaryn/xycraft/core/content/commands/ICommand`
- `tv/soaryn/xycraft/core/content/commands/StageCommand`
- `tv/soaryn/xycraft/core/content/commands/SystemCommand`
- `tv/soaryn/xycraft/core/content/registries/CoreCommands`

### recipes
- `tv/soaryn/xycraft/core/content/recipe/ChanceOutput`
- `tv/soaryn/xycraft/core/content/recipe/IRecipeBuilder`
- `tv/soaryn/xycraft/core/content/recipe/IRecipeContainer`
- `tv/soaryn/xycraft/core/content/recipe/IRecipeContent`
- `tv/soaryn/xycraft/core/content/recipe/IRecipeWithStage`
- `tv/soaryn/xycraft/core/content/recipe/RecipeContent`
- `tv/soaryn/xycraft/core/content/recipe/RecipeSerDes`

### network
- `tv/soaryn/xycraft/core/network/NetworkHandler`
- `tv/soaryn/xycraft/core/network/Packet`
- `tv/soaryn/xycraft/core/network/packets/CBPlayerColorSyncPacket`
- `tv/soaryn/xycraft/core/network/packets/CBRainShieldBlockPacket`
- `tv/soaryn/xycraft/core/network/packets/CBStageSyncPacket`
- `tv/soaryn/xycraft/core/network/packets/SBGhostSlotClickPacket`
- `tv/soaryn/xycraft/core/network/packets/SBGhostSlotScrollPacket`
- `tv/soaryn/xycraft/core/network/packets/SBGhostSlotSetPacket`
- `tv/soaryn/xycraft/core/network/packets/SBMenuComponentMessagePacket`
- `tv/soaryn/xycraft/core/network/packets/SBModifierKeyPacket`
- `tv/soaryn/xycraft/core/network/packets/SBPlayerColorChangePacket`

## Nested JarJar Modules

- `META-INF/jarjar/jgrapht-core-1.4.0.jar` — `?` (590 classes, license: ?)
- `META-INF/jarjar/jgrapht-ext-1.4.0.jar` — `?` (1 classes, license: ?)

