# Dossier: Sable (`sable`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/sable-neoforge-1.21.1-2.0.6.jar`
- **SHA-512:** `76d293ce751a01cb9c095a3659b0a41e03e005480bc9d76dfdc73ec7c2eabf7923740c7b077921d42616673c496cd5143569f2085ddcebe174fd91d81e2a04b8`
- **Size:** 12,986,135 bytes
- **Loader:** neoforge | **Version:** 2.0.6
- **License:** PolyForm Shield License 1.0.0 → **Policy:** `ARR_USE_JAR`
- **Authors:** RyanHCode
- **URL:** https://github.com/ryanhcode/sable/issues
- **Dependencies:** create, flywheel, sablecompanion, scalablelux, sodium
- **Totals:** 826 classes, 0 blockstates, 0 item models, 128 en_us lang keys

## Description

Interactive moving block structures with physics.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 1
- **`data/sable/`**: `tags`: 25, `physics_block_properties`: 19, `structure`: 5, `schematics`: 2, `floating_materials`: 1

## Asset Inventory (`assets/`)

- **`assets/flywheel/`**: `flywheel`: 10, `explanation.md`: 1
- **`assets/sable/`**: `lang`: 1, `pinwheel`: 1

## Top Java Packages

- `dev.ryanhcode.sable.network.packets.tcp` (15 classes)
- `dev.ryanhcode.sable.sublevel.render.fancy` (15 classes)
- `dev.ryanhcode.sable.neoforge.mixin.compatibility.create.frogports` (14 classes)
- `dev.ryanhcode.sable.neoforge.mixin.compatibility.create.render_fixes` (14 classes)
- `dev.ryanhcode.sable.neoforge.mixin.compatibility.create.schematics` (12 classes)
- `dev.ryanhcode.sable.api.physics.constraint` (11 classes)
- `dev.ryanhcode.sable.command` (11 classes)
- `dev.ryanhcode.sable.mixin.entity.entity_rotations_and_riding` (11 classes)
- `dev.ryanhcode.sable.util` (11 classes)
- `dev.ryanhcode.sable.api.block` (10 classes)
- `dev.ryanhcode.sable.neoforge.compatibility.flywheel` (10 classes)
- `dev.ryanhcode.sable.neoforge.mixin.compatibility.flywheel` (10 classes)
- `dev.ryanhcode.sable.command.argument.modifier_type` (9 classes)
- `dev.ryanhcode.sable.mixin.particle` (9 classes)
- `dev.ryanhcode.sable.platform` (9 classes)
- `dev.ryanhcode.sable.mixin.entity.entity_sublevel_collision` (8 classes)
- `dev.ryanhcode.sable.mixin.udp` (8 classes)
- `dev.ryanhcode.sable.neoforge.platform` (8 classes)
- `dev.ryanhcode.sable.network.udp` (8 classes)
- `dev.ryanhcode.sable` (7 classes)

## Key Java Classes (Sample)

### config
- `dev/ryanhcode/sable/SableClientConfig`
- `dev/ryanhcode/sable/SableConfig`
- `dev/ryanhcode/sable/SableServerConfig`
- `dev/ryanhcode/sable/api/physics/constraint/FixedConstraintConfiguration`
- `dev/ryanhcode/sable/api/physics/constraint/FreeConstraintConfiguration`
- `dev/ryanhcode/sable/api/physics/constraint/GenericConstraintConfiguration`
- `dev/ryanhcode/sable/api/physics/constraint/PhysicsConstraintConfiguration`
- `dev/ryanhcode/sable/api/physics/constraint/RotaryConstraintConfiguration`
- `dev/ryanhcode/sable/command/SableConfigCommands`
- `dev/ryanhcode/sable/config/SubLevelSettingsScreen`
- `dev/ryanhcode/sable/mixin/config/GameRendererAccessor`
- `dev/ryanhcode/sable/physics/config/FloatingBlockMaterialDataHandler`
- `dev/ryanhcode/sable/physics/config/PhysicsConfigData`
- `dev/ryanhcode/sable/physics/config/block_properties/BlockStateConditionSet`
- `dev/ryanhcode/sable/physics/config/block_properties/PhysicsBlockPropertiesDefinition`
- `dev/ryanhcode/sable/physics/config/block_properties/PhysicsBlockPropertiesDefinitionLoader`
- `dev/ryanhcode/sable/physics/config/block_properties/PhysicsBlockPropertyHelper`
- `dev/ryanhcode/sable/physics/config/block_properties/PhysicsBlockPropertyTypes`
- `dev/ryanhcode/sable/physics/config/dimension_physics/BezierResourceFunction`
- `dev/ryanhcode/sable/physics/config/dimension_physics/DimensionPhysics`
- `dev/ryanhcode/sable/physics/config/dimension_physics/DimensionPhysicsData`

### events
- `dev/ryanhcode/sable/SableCommonEvents`
- `dev/ryanhcode/sable/annotation/MixinModVersionConstraint`
- `dev/ryanhcode/sable/api/event/SablePostPhysicsTickEvent`
- `dev/ryanhcode/sable/api/event/SablePrePhysicsTickEvent`
- `dev/ryanhcode/sable/api/event/SableSubLevelContainerReadyEvent`
- `dev/ryanhcode/sable/debug/SableClientGizmoHandler`
- `dev/ryanhcode/sable/mixin/AbstractSableMixinPlugin`
- `dev/ryanhcode/sable/mixin/assembly/AbstractFurnaceBlockEntityMixin`
- `dev/ryanhcode/sable/mixin/block_decal_render/LevelRendererMixin`
- `dev/ryanhcode/sable/mixin/block_decal_render/ServerLevelMixin`
- `dev/ryanhcode/sable/mixin/block_placement/BlockPlaceContextMixin`
- `dev/ryanhcode/sable/mixin/block_placement/EntityGetterMixin`
- `dev/ryanhcode/sable/mixin/block_placement/UseOnContextMixin`
- `dev/ryanhcode/sable/mixin/block_properties/BlockStateMixin`
- `dev/ryanhcode/sable/mixin/camera/camera_rotation/CompassItemPropertyFunctionMixin`
- `dev/ryanhcode/sable/mixin/camera/camera_rotation/EntityMixin`
- `dev/ryanhcode/sable/mixin/camera/camera_rotation/GuiMixin`
- `dev/ryanhcode/sable/mixin/camera/camera_zoom/CameraMixin`
- `dev/ryanhcode/sable/mixin/camera/camera_zoom/MouseHandlerMixin`
- `dev/ryanhcode/sable/mixin/camera/new_camera_types/CameraTypeMixin`
- `dev/ryanhcode/sable/mixin/camera/new_camera_types/GameRendererMixin`
- `dev/ryanhcode/sable/mixin/camera/new_camera_types/MinecraftMixin`
- `dev/ryanhcode/sable/mixin/chunk_container_replacement/LevelChunkSectionMixin`
- `dev/ryanhcode/sable/mixin/climbing_sub_levels/LivingEntityMixin`
- `dev/ryanhcode/sable/mixin/clip_overwrite/BlockGetterMixin`

### blocks
- `dev/ryanhcode/sable/api/block/BlockEntitySubLevelActor`
- `dev/ryanhcode/sable/api/block/BlockEntitySubLevelReactionWheel`
- `dev/ryanhcode/sable/api/block/BlockSubLevelAssemblyListener`
- `dev/ryanhcode/sable/api/block/BlockSubLevelCollisionShape`
- `dev/ryanhcode/sable/api/block/BlockSubLevelCustomCenterOfMass`
- `dev/ryanhcode/sable/api/block/BlockSubLevelDynamicCollider`
- `dev/ryanhcode/sable/api/block/BlockSubLevelLiftProvider`
- `dev/ryanhcode/sable/api/block/BlockWithSubLevelCollisionCallback`
- `dev/ryanhcode/sable/api/block/propeller/BlockEntityPropeller`
- `dev/ryanhcode/sable/api/block/propeller/BlockEntitySubLevelPropellerActor`

### block_entities
- `dev/ryanhcode/sable/api/block/BlockEntitySubLevelActor`
- `dev/ryanhcode/sable/api/block/BlockEntitySubLevelReactionWheel`
- `dev/ryanhcode/sable/api/block/propeller/BlockEntityPropeller`
- `dev/ryanhcode/sable/api/block/propeller/BlockEntitySubLevelPropellerActor`
- `dev/ryanhcode/sable/mixin/assembly/AbstractFurnaceBlockEntityMixin`
- `dev/ryanhcode/sable/mixin/conduit/ConduitBlockEntityMixin`
- `dev/ryanhcode/sable/mixin/enchanting_table/EnchantingTableBlockEntityMixin`
- `dev/ryanhcode/sable/mixin/entity/falling_block/FallingBlockEntityMixin`
- `dev/ryanhcode/sable/mixin/sign_interaction/SignBlockEntityMixin`
- `dev/ryanhcode/sable/mixin/sublevel_render/BlockEntityRenderDispatcherMixin`
- `dev/ryanhcode/sable/mixinhelpers/sublevel_render/vanilla/VanillaSubLevelBlockEntityRenderer`
- `dev/ryanhcode/sable/mixinterface/BlockEntityRenderDispatcherExtension`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/basin_interactions/BasinBlockEntityMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/basin_interactions/BasinOperatingBlockEntityMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/behaviour_compatibility/BlockEntityBehaviourMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/behaviour_compatibility/harvester_block_entity/HarvesterBlockEntityMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/behaviour_compatibility/harvester_block_entity/HarvesterBlockEntityUsageMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/belt/BeltBlockEntityMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/blaze_burner/BlazeBurnerBlockEntityMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/block_breakers/BlockBreakingKineticBlockEntityDamageMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/block_breakers/BlockBreakingKineticBlockEntityMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/chain_conveyor/ChainConveyorBlockEntityMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/crushing_wheel_entity_processing/CrushingWheelControllerBlockEntityMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/deployer/DeployerBlockEntityMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/display_link/DisplayLinkBlockEntityMixin`

### commands
- `dev/ryanhcode/sable/api/command/SableCommandHelper`
- `dev/ryanhcode/sable/api/command/SubLevelArgumentType`
- `dev/ryanhcode/sable/command/SableAssembleCommands`
- `dev/ryanhcode/sable/command/SableCommand`
- `dev/ryanhcode/sable/command/SableConfigCommands`
- `dev/ryanhcode/sable/command/SableJointCommands`
- `dev/ryanhcode/sable/command/SablePhysicsCommands`
- `dev/ryanhcode/sable/command/SableSpawnCommands`
- `dev/ryanhcode/sable/command/SableStorageCommands`
- `dev/ryanhcode/sable/command/SableSubLevelCommands`
- `dev/ryanhcode/sable/command/Vec3ArgumentAbsolute`
- `dev/ryanhcode/sable/command/argument/SubLevelSelectorModifierType`
- `dev/ryanhcode/sable/command/argument/SubLevelSelectorModifiers`
- `dev/ryanhcode/sable/command/argument/SubLevelSelectorType`
- `dev/ryanhcode/sable/command/argument/SubLevelSuggestionProvider`
- `dev/ryanhcode/sable/command/argument/modifier_type/SubLevelDoubleFilter`
- `dev/ryanhcode/sable/command/argument/modifier_type/SubLevelDoubleRangeFilter`
- `dev/ryanhcode/sable/command/argument/modifier_type/SubLevelLimitFilter`
- `dev/ryanhcode/sable/command/argument/modifier_type/SubLevelNameFilter`
- `dev/ryanhcode/sable/command/argument/modifier_type/SubLevelSortModifier`
- `dev/ryanhcode/sable/command/argument/selector/SubLevelTarget`
- `dev/ryanhcode/sable/command/argument/selector/SubLevelTargetNone`
- `dev/ryanhcode/sable/command/argument/selector/SubLevelTargetSelector`
- `dev/ryanhcode/sable/command/argument/selector/SubLevelTargetUUID`
- `dev/ryanhcode/sable/command/data_accessor/SubLevelDataAccessor`

### entities
- `dev/ryanhcode/sable/api/entity/EntitySubLevelUtil`
- `dev/ryanhcode/sable/mixin/entity/arrows_hit_blocks/AbstractArrowMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_in_blocks/EntityMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/ClientPacketListenerMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/EntityMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/EntityRenderDispatcherMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/LivingEntityMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/ServerEntityMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/effects/EntityMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/effects/LivingEntityMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/effects/LocalPlayerMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/packet_mixin/ClientboundMoveEntityPacketPosMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/packet_mixin/ClientboundMoveEntityPacketPosRotMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/packet_mixin/ClientboundTeleportEntityPacketMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/player/LocalPlayerMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/player/RemotePlayerMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/player/ServerGamePacketListenerImplMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/player/ServerPlayerMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/player/ServerboundMovePlayerPacketMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_turn_with_sub_levels/GameRendererMixin`
- `dev/ryanhcode/sable/mixin/entity/entity_aabb_lookup/ClientLevelMixin`
- `dev/ryanhcode/sable/mixin/entity/entity_aabb_lookup/ServerLevelMixin`
- `dev/ryanhcode/sable/mixin/entity/entity_ai/EatBlockGoalMixin`
- `dev/ryanhcode/sable/mixin/entity/entity_collision/CollisionContextMixin`
- `dev/ryanhcode/sable/mixin/entity/entity_collision/EntityMixin`

### network
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/ClientPacketListenerMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/packet_mixin/ClientboundMoveEntityPacketPosMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/packet_mixin/ClientboundMoveEntityPacketPosRotMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/packet_mixin/ClientboundTeleportEntityPacketMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/player/ServerGamePacketListenerImplMixin`
- `dev/ryanhcode/sable/mixin/entity/entities_stick_sublevels/player/ServerboundMovePlayerPacketMixin`
- `dev/ryanhcode/sable/mixin/entity/entity_rotations_and_riding/ClientPacketListenerMixin`
- `dev/ryanhcode/sable/mixin/entity/entity_sublevel_collision/ServerGamePacketListenerImplMixin`
- `dev/ryanhcode/sable/mixin/loaded_chunk_debug/BlockUpdatePacketMixin`
- `dev/ryanhcode/sable/mixin/plot/lighting/ClientPacketListenerMixin`
- `dev/ryanhcode/sable/mixinterface/entity/entities_stick_sublevels/packet_mixin/PacketActuallyInSubLevelExtension`
- `dev/ryanhcode/sable/mixinterface/entity/entities_stick_sublevels/player/ServerboundMovePlayerPacketExtension`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/frogports/ChainPackageInteractionPacketMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/frogports/PackagePortPlacementPacketMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/schematics/SchematicPlacePacketMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/super_glue/SuperGlueRemovalPacketMixin`
- `dev/ryanhcode/sable/neoforge/mixin/compatibility/create/tracks/CurvedTrackDestroyPacketMixin`
- `dev/ryanhcode/sable/network/client/ClientSableInterpolationState`
- `dev/ryanhcode/sable/network/client/ClientSubLevelPunchHelper`
- `dev/ryanhcode/sable/network/client/SableClientNetworkEventLoop`
- `dev/ryanhcode/sable/network/client/SubLevelSnapshotInterpolator`
- `dev/ryanhcode/sable/network/packets/ClientboundSableSnapshotDualPacket`
- `dev/ryanhcode/sable/network/packets/ClientboundSableSnapshotInfoDualPacket`
- `dev/ryanhcode/sable/network/packets/PacketReceiveMode`
- `dev/ryanhcode/sable/network/packets/tcp/ClientboundChangeBoundsSubLevelPacket`

### menus_screens
- `dev/ryanhcode/sable/mixin/plot/container/ClientLevelMixin`
- `dev/ryanhcode/sable/mixin/plot/container/ServerLevelMixin`

## Nested JarJar Modules

- `META-INF/jarjar/dev.ryanhcode.sable.sable-sable_rapier-1.21.1-2.0.6.jar` — `sable_rapier` (16 classes, license: )
- `META-INF/jarjar/sable-companion-common-1.21.1-1.6.0.jar` — `sablecompanion` (14 classes, license: MIT)
- `META-INF/jarjar/veil-neoforge-1.21.1-4.3.2.jar` — `veil` (956 classes, license: LGPLv3)

