# Dossier: Create Bits 'n' Bobs (`bits_n_bobs`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/bits_n_bobs-2.3.5.jar`
- **SHA-512:** `33aaa835f1b1774a2b2f14ed6015efdf47a5b3827e702814c651ccde08ef5fda7572f6734c3b0f136795b45972a153c8dfe330df708b6487e58e18a29c689cb8`
- **Size:** 2,433,531 bytes
- **Loader:** neoforge | **Version:** 2.3.5
- **License:** MIT → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Cake, Kipti, NormalGuy, Astral, Spydnel
- **URL:** -
- **Dependencies:** azimuth, bits_n_tracks, create, create_connected, createcasing, dndecor, struts, tfmg
- **Totals:** 395 classes, 150 blockstates, 113 item models, 244 en_us lang keys

## Description

Decorative and mechanical additions to create!

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/bits_n_bobs/`**: `recipe`: 163, `loot_table`: 148, `advancement`: 145, `tags`: 28, `worldgen`: 1
- **`data/c/`**: `tags`: 2
- **`data/create/`**: `tags`: 18, `advancement`: 14, `recipe`: 14
- **`data/minecraft/`**: `tags`: 10
- **`data/railways/`**: `tags`: 1
- **`data/sable/`**: `tags`: 4

## Asset Inventory (`assets/`)

- **`assets/bits_n_bobs/`**: `models`: 664, `textures`: 405, `blockstates`: 148, `lang`: 20, `ponder`: 10, `flywheel`: 4
- **`assets/create/`**: `models`: 2, `blockstates`: 2
- **`assets/create_connected/`**: `models`: 2
- **`assets/create_hypertube/`**: `models`: 1
- **`assets/minecraft/`**: `textures`: 2

## Recipe Types

- `minecraft:stonecutting`: 72
- `minecraft:crafting_shaped`: 51
- `minecraft:crafting_shapeless`: 50
- `create:splashing`: 3
- `create:item_application`: 1

## Top Java Packages

- `com.kipti.bnb.mixin` (25 classes)
- `com.kipti.bnb.registry.core` (16 classes)
- `com.kipti.bnb.content.trinkets.nixie.foundation` (14 classes)
- `com.kipti.bnb.content.decoration.palette` (14 classes)
- `com.kipti.bnb.content.kinetics.cogwheel_chain.graph` (11 classes)
- `com.kipti.bnb.foundation` (11 classes)
- `com.kipti.bnb.content.trinkets.light.headlamp.rendering.pipeline.block_entity` (10 classes)
- `com.kipti.bnb.content.decoration.cogwheel_material` (10 classes)
- `com.kipti.bnb.content.kinetics.gigantic_cogwheel` (10 classes)
- `com.kipti.bnb.content.decoration.weathered_girder` (9 classes)
- `com.kipti.bnb.content.decoration.truss` (8 classes)
- `com.kipti.bnb.content.kinetics.cogwheel_chain.edit` (8 classes)
- `com.kipti.bnb.content.trinkets.light.headlamp` (7 classes)
- `com.kipti.bnb.content.decoration.grating` (7 classes)
- `com.kipti.bnb.content.kinetics.cogwheel_chain.shape` (7 classes)
- `com.kipti.bnb` (6 classes)
- `com.kipti.bnb.content.kinetics.cogwheel_chain.behaviour` (6 classes)
- `com.kipti.bnb.content.kinetics.cogwheel_chain.placement` (6 classes)
- `com.kipti.bnb.foundation.caching` (6 classes)
- `com.kipti.bnb.registry.client` (6 classes)

## Key Java Classes (Sample)

### events
- `com/kipti/bnb/CommonEvents`
- `com/kipti/bnb/compat/computercraft/implementation/peripherals/HeadlampQueuedOperationHandler`
- `com/kipti/bnb/content/kinetics/cogwheel_chain/shape/CogwheelChainInteractionHandler`
- `com/kipti/bnb/content/kinetics/cogwheel_chain/edit/CogwheelChainPartialEditInteractionHandler`
- `com/kipti/bnb/content/kinetics/cogwheel_chain/edit/CogwheelChainPartialEditDisplayHandler`
- `com/kipti/bnb/content/kinetics/cogwheel_chain/migration/ChainMigrationEvents`
- `com/kipti/bnb/content/kinetics/cogwheel_chain/riding/ServerCogwheelChainRidingHandler`
- `com/kipti/bnb/foundation/BnbCommonEvents`
- `com/kipti/bnb/foundation/behaviour/drag/DragInteractionClientHandler`
- `com/kipti/bnb/foundation/client/ClientEvents`
- `com/kipti/bnb/foundation/config/ReleaseLockTooltipHandler`
- `com/kipti/bnb/mixin_accessor/FlywheelAccessibleKineticNetwork`
- `com/kipti/bnb/mixin_accessor/ReverseRenderableBakedGlyph`
- `com/kipti/bnb/mixin_accessor/DynamicComponentMigrator`
- `com/kipti/bnb/mixin_accessor/FontAccess`
- `com/kipti/bnb/mixin/AbstractContraptionEntityMixin`
- `com/kipti/bnb/mixin/AllCreatePonderScenesMixin`
- `com/kipti/bnb/mixin/BakedGlyphMixin`
- `com/kipti/bnb/mixin/ChainConveyorRidingHandlerAccessor`
- `com/kipti/bnb/mixin/ChainConveyorRidingHandlerMixin`
- `com/kipti/bnb/mixin/ComputerBehaviourMixin`
- `com/kipti/bnb/mixin/ConfigChangeAccessor`
- `com/kipti/bnb/mixin/ContraptionColliderMixin`
- `com/kipti/bnb/mixin/CreateClientMixin`
- `com/kipti/bnb/mixin/DynamicComponentMixin`

### block_entities
- `com/kipti/bnb/content/trinkets/light/headlamp/rendering/pipeline/block_entity/HeadlampBlockEntityRenderer`
- `com/kipti/bnb/content/trinkets/light/headlamp/HeadlampBlockEntity`
- `com/kipti/bnb/content/trinkets/nixie/foundation/GenericNixieDisplayBlockEntity`
- `com/kipti/bnb/content/decoration/truss/TrussFluidPipeBlockEntity`
- `com/kipti/bnb/content/kinetics/chain_pulley/ChainPulleyBlockEntity`
- `com/kipti/bnb/content/kinetics/cogwheel_carriage/block/CogwheelChainCarriageBlockEntity`
- `com/kipti/bnb/content/kinetics/cogwheel_chain/migration/MigratingSimpleKineticBlockEntity`
- `com/kipti/bnb/content/kinetics/flywheel_bearing/FlywheelBearingBlockEntity`
- `com/kipti/bnb/content/kinetics/flywheel_bearing/FlywheelBearingBlockEntityRenderer`
- `com/kipti/bnb/content/kinetics/gigantic_cogwheel/GiganticCogwheelBlockEntity`
- `com/kipti/bnb/content/kinetics/throttle_lever/ThrottleLeverBlockEntity`
- `com/kipti/bnb/content/kinetics/throttle_lever/ThrottleLeverBlockEntityRenderer`
- `com/kipti/bnb/foundation/client/GenericBlockEntityRenderModels`
- `com/kipti/bnb/registry/client/BnbBlockEntityBehaviourRenderers`
- `com/kipti/bnb/mixin/KineticBlockEntityMixin`
- `com/kipti/bnb/mixin/dyeable/fluid_tank/FluidTankBlockEntityMixin`
- `com/kipti/bnb/mixin/cogwheel_material/SafeBlockEntityRendererMixin`
- `com/kipti/bnb/mixin/KineticBlockEntityVisualMixin`

### config
- `com/kipti/bnb/content/trinkets/nixie/foundation/ConfigurableDisplayOptionTransform`
- `com/kipti/bnb/foundation/BnbConfigBridge`
- `com/kipti/bnb/foundation/config/conditions/BnbFeatureEnabledCondition`
- `com/kipti/bnb/foundation/config/conditions/BnbFeatureItemEnabledCondition`
- `com/kipti/bnb/foundation/config/ReleaseLockTooltipHandler`
- `com/kipti/bnb/foundation/config/BnbServerConfig`
- `com/kipti/bnb/foundation/config/BnbCommonConfig`
- `com/kipti/bnb/registry/core/BnbConfigs`
- `com/kipti/bnb/mixin/ConfigChangeAccessor`
- `com/kipti/bnb/mixin/SubMenuConfigScreenMixin`

### blocks
- `com/kipti/bnb/content/kinetics/cogwheel_carriage/block/CogwheelChainCarriageBlock`
- `com/kipti/bnb/content/kinetics/cogwheel_carriage/block/CogwheelChainCarriageBlockEntity`
- `com/kipti/bnb/content/kinetics/cogwheel_carriage/block/CogwheelChainCarriageMovementBehaviour`
- `com/kipti/bnb/content/kinetics/cogwheel_carriage/block/CogwheelChainCarriageMovingInteraction`
- `com/kipti/bnb/content/kinetics/cogwheel_chain/block/EmptyFlangedGearBlock`
- `com/kipti/bnb/content/kinetics/cogwheel_chain/block/IFlangedCogWheel`
- `com/kipti/bnb/content/kinetics/cogwheel_chain/block/IExclusiveCogwheelChainBlock`
- `com/kipti/bnb/registry/content/blocks/deco/BnbDecorativeBlocks`
- `com/kipti/bnb/registry/content/blocks/encased/BnbExtraEncasedBlocks`
- `com/kipti/bnb/registry/content/blocks/BnbBracketBlocks`
- `com/kipti/bnb/registry/content/blocks/BnbKineticBlocks`
- `com/kipti/bnb/registry/content/blocks/BnbTrinketBlocks`

### commands
- `com/kipti/bnb/foundation/command/BnbCommands`

### menus_screens
- `com/kipti/bnb/foundation/gui/screen/BnbFeatureGroupEntry`

### items
- `com/kipti/bnb/registry/content/BnbItems`

### network
- `com/kipti/bnb/mixin/ServerGamePacketListenerImplAccessor`
- `com/kipti/bnb/network/packets/from_client/CogwheelChainCarriageQueueDisassemblyPacket`
- `com/kipti/bnb/network/packets/from_client/CogwheelChainRidingPacket`
- `com/kipti/bnb/network/packets/from_client/DragInteractionUpdatePacket`
- `com/kipti/bnb/network/packets/from_client/WrenchCogwheelChainPacket`
- `com/kipti/bnb/network/packets/from_client/PartialEditCogwheelChainPacket`
- `com/kipti/bnb/network/packets/from_client/PlaceCogwheelChainPacket`
- `com/kipti/bnb/network/packets/to_client/ApplyHeadlampQueuedOperationsPacket`
- `com/kipti/bnb/network/packets/to_client/CogwheelChainCarriageUpdateDistPacket`
- `com/kipti/bnb/network/packets/to_client/CogwheelChainRidingBroadcastPacket`
- `com/kipti/bnb/network/packets/to_client/PeekCogwheelChainControllerHighlightPacket`
- `com/kipti/bnb/network/BnbPackets`

## Nested JarJar Modules

- `META-INF/jarjar/sable-companion-common-1.21.1-1.4.2.jar` — `sablecompanion` (14 classes, license: MIT)

