# Dossier: Immersive Engineering (`immersiveengineering`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ImmersiveEngineering-1.21.1-12.4.2-194.jar`
- **SHA-512:** `862523e84747a8b7eaa65f9b3c337fa832ef9efd0545c27f68e350e01f482c7a1242d0e4bdc2caff3d7eb033508b43a353fcd7150c9b544d0c05765ca2a551b3`
- **Size:** 14,232,121 bytes
- **Loader:** neoforge | **Version:** 12.4.2-194
- **License:** Blu's License of Common Sense → **Policy:** `ARR_USE_JAR`
- **Authors:** BluSunrize and Damien A.W. Hazard
- **URL:** https://minecraft.curseforge.com/projects/immersive-engineering/
- **Dependencies:** jei
- **Totals:** 1841 classes, 390 blockstates, 691 item models, 1952 en_us lang keys

## Description

A tech based mod focused on realism.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 182
- **`data/chiselsandbits/`**: `tags`: 1
- **`data/curios/`**: `tags`: 2
- **`data/immersiveengineering/`**: `recipe`: 1268, `advancement`: 731, `loot_table`: 400, `structure`: 72, `tags`: 58, `banner_pattern`: 28, `damage_type`: 28, `worldgen`: 16, `rs_pieces_spawn_counts`: 12, `rs_pool_additions`: 12, `neoforge`: 7, `loot_modifiers`: 3, `wolf_variant`: 1
- **`data/minecraft/`**: `tags`: 62
- **`data/neoforge/`**: `data_maps`: 1, `loot_modifiers`: 1
- **`data/tconstruct/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/immersiveengineering/`**: `models`: 2176, `textures`: 1195, `manual_old`: 1070, `blockstates`: 390, `manual`: 341, `sounds`: 62, `transformations`: 44, `lang`: 23, `shaders`: 9, `particles`: 4, `materials`: 3, `changelog.json`: 1, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 443
- `immersiveengineering:crusher`: 106
- `immersiveengineering:metal_press`: 96
- `immersiveengineering:arc_furnace`: 78
- `immersiveengineering:sawmill`: 72
- `minecraft:crafting_shapeless`: 65
- `immersiveengineering:blueprint`: 61
- `minecraft:stonecutting`: 46
- `minecraft:smelting`: 42
- `immersiveengineering:cloche`: 40
- `minecraft:blasting`: 38
- `immersiveengineering:hammer_crushing`: 30
- `immersiveengineering:bottling_machine`: 28
- `immersiveengineering:mineral_mix`: 24
- `immersiveengineering:shaped_fluid`: 18
- `immersiveengineering:alloy`: 8
- `immersiveengineering:turn_and_copy`: 8
- `immersiveengineering:fermenter`: 8
- `immersiveengineering:squeezer`: 6
- `immersiveengineering:thermoelectric_source`: 6
- `immersiveengineering:fertilizer`: 5
- `immersiveengineering:blast_furnace_fuel`: 4
- `immersiveengineering:refinery`: 4
- `immersiveengineering:generated_list`: 3
- `immersiveengineering:coke_oven`: 3

## Top Java Packages

- `blusunrize.immersiveengineering.common.blocks.metal` (108 classes)
- `blusunrize.immersiveengineering.common.items` (86 classes)
- `blusunrize.immersiveengineering.common.gui` (85 classes)
- `blusunrize.immersiveengineering.common.blocks` (65 classes)
- `blusunrize.immersiveengineering.common.blocks.multiblocks.logic` (58 classes)
- `blusunrize.immersiveengineering.common.register` (55 classes)
- `blusunrize.immersiveengineering.client.gui` (51 classes)
- `blusunrize.immersiveengineering.common.blocks.wooden` (42 classes)
- `blusunrize.immersiveengineering.api.tool` (40 classes)
- `blusunrize.immersiveengineering.client.utils` (38 classes)
- `blusunrize.immersiveengineering.client.models.obj.callback.block` (37 classes)
- `blusunrize.immersiveengineering.client.render.tile` (35 classes)
- `blusunrize.lib.manual` (35 classes)
- `blusunrize.immersiveengineering.common.util` (34 classes)
- `blusunrize.immersiveengineering.common.network` (33 classes)
- `blusunrize.immersiveengineering.api.crafting` (33 classes)
- `blusunrize.immersiveengineering.common.blocks.multiblocks` (32 classes)
- `blusunrize.immersiveengineering.client.models` (31 classes)
- `blusunrize.immersiveengineering.common.crafting` (31 classes)
- `blusunrize.immersiveengineering.common.crafting.serializers` (31 classes)

## Key Java Classes (Sample)

### events
- `blusunrize/immersiveengineering/client/ClientEventHandler`
- `blusunrize/immersiveengineering/client/EarmuffHandler`
- `blusunrize/immersiveengineering/client/IEDefaultColourHandlers`
- `blusunrize/immersiveengineering/common/blocks/multiblocks/logic/arcfurnace/ArcFurnaceInputHandler`
- `blusunrize/immersiveengineering/common/blocks/multiblocks/logic/bottling_machine/BottlingInsertionHandler`
- `blusunrize/immersiveengineering/common/blocks/multiblocks/logic/FurnaceHandler`
- `blusunrize/immersiveengineering/common/blocks/multiblocks/logic/mixer/MixingProcess`
- `blusunrize/immersiveengineering/common/blocks/multiblocks/process/DirectProcessingItemHandler`
- `blusunrize/immersiveengineering/common/EventHandler`
- `blusunrize/immersiveengineering/common/fluids/ArrayFluidHandler`
- `blusunrize/immersiveengineering/common/fluids/IEItemFluidHandler`
- `blusunrize/immersiveengineering/common/mixin/CaptureOwner`
- `blusunrize/immersiveengineering/common/mixin/CaptureOwnerInjectionInfo`
- `blusunrize/immersiveengineering/common/mixin/CaptureOwnerInjector`
- `blusunrize/immersiveengineering/common/mixin/IEMixinConfig`
- `blusunrize/immersiveengineering/common/util/commands/CommandHandler`
- `blusunrize/immersiveengineering/common/util/compat/computers/generic/EventWaiterResult`
- `blusunrize/immersiveengineering/common/util/compat/jei/AssemblerRecipeTransferHandler`
- `blusunrize/immersiveengineering/common/util/compat/jei/FluidSorterGhostHandler`
- `blusunrize/immersiveengineering/common/util/compat/jei/IEGhostItemHandler`
- `blusunrize/immersiveengineering/common/util/IEIMCHandler`
- `blusunrize/immersiveengineering/common/util/inventory/IEInventoryHandler`
- `blusunrize/immersiveengineering/common/util/inventory/SlotwiseItemHandler`
- `blusunrize/immersiveengineering/common/util/inventory/WrappingItemHandler`
- `blusunrize/immersiveengineering/common/util/sound/NoisyToolSoundHandler`

### menus_screens
- `blusunrize/immersiveengineering/client/gui/AlloySmelterScreen`
- `blusunrize/immersiveengineering/client/gui/ArcFurnaceScreen`
- `blusunrize/immersiveengineering/client/gui/AssemblerScreen`
- `blusunrize/immersiveengineering/client/gui/AutoWorkbenchScreen`
- `blusunrize/immersiveengineering/client/gui/BlastFurnaceScreen`
- `blusunrize/immersiveengineering/client/gui/ChemTurretScreen`
- `blusunrize/immersiveengineering/client/gui/ChunkLoaderScreen`
- `blusunrize/immersiveengineering/client/gui/CircuitTableScreen`
- `blusunrize/immersiveengineering/client/gui/ClientBlockEntityScreen`
- `blusunrize/immersiveengineering/client/gui/ClocheScreen`
- `blusunrize/immersiveengineering/client/gui/CokeOvenScreen`
- `blusunrize/immersiveengineering/client/gui/CraftingTableScreen`
- `blusunrize/immersiveengineering/client/gui/CrateScreen`
- `blusunrize/immersiveengineering/client/gui/elements/GuiButtonBoolean`
- `blusunrize/immersiveengineering/client/gui/elements/GuiButtonCheckbox`
- `blusunrize/immersiveengineering/client/gui/elements/GuiButtonDyeColor`
- `blusunrize/immersiveengineering/client/gui/elements/GuiButtonIE`
- `blusunrize/immersiveengineering/client/gui/elements/GuiButtonItem`
- `blusunrize/immersiveengineering/client/gui/elements/GuiButtonLogicCircuitRegister`
- `blusunrize/immersiveengineering/client/gui/elements/GuiButtonState`
- `blusunrize/immersiveengineering/client/gui/elements/GuiReactiveList`
- `blusunrize/immersiveengineering/client/gui/elements/GuiSelectBox`
- `blusunrize/immersiveengineering/client/gui/elements/GuiSelectingList`
- `blusunrize/immersiveengineering/client/gui/elements/GuiSliderIE`
- `blusunrize/immersiveengineering/client/gui/elements/ITooltipWidget`

### block_entities
- `blusunrize/immersiveengineering/client/gui/ClientBlockEntityScreen`
- `blusunrize/immersiveengineering/client/render/tile/IEBlockEntityRenderer`
- `blusunrize/immersiveengineering/common/blocks/cloth/BalloonBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/cloth/ShaderBannerBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/cloth/StripCurtainBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/generic/ImmersiveConnectableBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/IEBaseBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/IEHangingSignBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/IESignBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/AbstractTransformerBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/BlastFurnacePreheaterBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/BreakerSwitchBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/CapacitorBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/CapacitorCreativeBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/ChargingStationBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/ChuteBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/ClocheBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/ConnectorBundledBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/ConnectorProbeBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/ConnectorRedstoneBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/ConnectorStructuralBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/ConveyorBeltBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/DynamoBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/ElectricLanternBlockEntity`
- `blusunrize/immersiveengineering/common/blocks/metal/ElectromagnetBlockEntity`

### config
- `blusunrize/immersiveengineering/client/models/ModelConfigurableSides`
- `blusunrize/immersiveengineering/common/config/IEClientConfig`
- `blusunrize/immersiveengineering/common/config/IECommonConfig`
- `blusunrize/immersiveengineering/common/config/IEServerConfig`
- `blusunrize/immersiveengineering/common/mixin/IEMixinConfig`
- `blusunrize/immersiveengineering/common/util/compat/top/SideConfigProvider`
- `blusunrize/immersiveengineering/api/tool/IConfigurableTool`

### blocks
- `blusunrize/immersiveengineering/client/models/obj/callback/block/BalloonCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/BottlingMachineCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/BreakerSwitchCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/BucketWheelCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/CagelampCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/ChunkLoaderCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/ChuteCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/ClocheCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/FloodlightCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/LanternCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/LogicUnitCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/PipeCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/PostCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/ProbeConnectorCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/RazorWireCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/RSConnectorCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/ShelfCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/SirenCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/StructuralArmCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/StructuralConnectorCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/TimerCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/TurretCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/block/WorkbenchCallbacks`
- `blusunrize/immersiveengineering/common/blocks/IESignBlocks`
- `blusunrize/immersiveengineering/common/blocks/multiblocks/IEMultiblocks`

### items
- `blusunrize/immersiveengineering/client/models/obj/callback/item/BuzzsawCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/item/ChemthrowerCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/item/DrillCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/item/FluorescentTubeCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/item/PowerpackCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/item/RailgunCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/item/RevolverCallbacks`
- `blusunrize/immersiveengineering/client/models/obj/callback/item/ShieldCallbacks`
- `blusunrize/immersiveengineering/common/register/IEItems`

### entities
- `blusunrize/immersiveengineering/client/render/entity/BulwarkRenderer`
- `blusunrize/immersiveengineering/client/render/entity/ChemthrowerShotRenderer`
- `blusunrize/immersiveengineering/client/render/entity/CommandoRenderer`
- `blusunrize/immersiveengineering/client/render/entity/FluorescentTubeRenderer`
- `blusunrize/immersiveengineering/client/render/entity/FusilierRenderer`
- `blusunrize/immersiveengineering/client/render/entity/IEExplosiveRenderer`
- `blusunrize/immersiveengineering/client/render/entity/IEMinecartRenderer`
- `blusunrize/immersiveengineering/client/render/entity/IEModelLayers`
- `blusunrize/immersiveengineering/client/render/entity/NoneRenderer`
- `blusunrize/immersiveengineering/client/render/entity/RailgunShotRenderer`
- `blusunrize/immersiveengineering/client/render/entity/RevolvershotRenderer`
- `blusunrize/immersiveengineering/client/render/entity/SawbladeRenderer`
- `blusunrize/immersiveengineering/client/render/entity/ShaderMinecartRenderer`

### commands
- `blusunrize/immersiveengineering/client/render/entity/CommandoRenderer`
- `blusunrize/immersiveengineering/common/entities/illager/Commando`
- `blusunrize/immersiveengineering/common/util/commands/ClientCommands`
- `blusunrize/immersiveengineering/common/util/commands/CommandHandler`
- `blusunrize/immersiveengineering/common/util/commands/CommandMineral`
- `blusunrize/immersiveengineering/common/util/commands/CommandShaders`
- `blusunrize/immersiveengineering/common/util/commands/IEArgumentTypes`
- `blusunrize/immersiveengineering/common/util/commands/MineralArgument`

### network
- `blusunrize/immersiveengineering/common/network/IMessage`
- `blusunrize/immersiveengineering/common/network/MessageBirthdayParty`
- `blusunrize/immersiveengineering/common/network/MessageBlockEntitySync`
- `blusunrize/immersiveengineering/common/network/MessageContainerData`
- `blusunrize/immersiveengineering/common/network/MessageContainerUpdate`
- `blusunrize/immersiveengineering/common/network/MessageCrateName`
- `blusunrize/immersiveengineering/common/network/MessageIncognitoSync`
- `blusunrize/immersiveengineering/common/network/MessageMagnetEquip`
- `blusunrize/immersiveengineering/common/network/MessageMaintenanceKit`
- `blusunrize/immersiveengineering/common/network/MessageMinecartShaderSync`
- `blusunrize/immersiveengineering/common/network/MessageMultiblockSync`
- `blusunrize/immersiveengineering/common/network/MessageNoisyToolAttack`
- `blusunrize/immersiveengineering/common/network/MessageNoisyToolHarvestUpdate`
- `blusunrize/immersiveengineering/common/network/MessageNoSpamChat`
- `blusunrize/immersiveengineering/common/network/MessageObstructedConnection`
- `blusunrize/immersiveengineering/common/network/MessageOpenManual`
- `blusunrize/immersiveengineering/common/network/MessagePowerpackAntenna`
- `blusunrize/immersiveengineering/common/network/MessageRedstoneLevel`
- `blusunrize/immersiveengineering/common/network/MessageRequestEnergyUpdate`
- `blusunrize/immersiveengineering/common/network/MessageRequestRedstoneUpdate`
- `blusunrize/immersiveengineering/common/network/MessageRevolverRotate`
- `blusunrize/immersiveengineering/common/network/MessageScrollwheelItem`
- `blusunrize/immersiveengineering/common/network/MessageSetGhostSlots`
- `blusunrize/immersiveengineering/common/network/MessageShaderManual`
- `blusunrize/immersiveengineering/common/network/MessageSkyhookSync`

## Nested JarJar Modules

- `META-INF/jarjar/BlockModelSplitter-2.0.1.jar` — `?` (19 classes, license: ?)
- `META-INF/jarjar/DualCodecs-0.1.2.jar` — `?` (42 classes, license: ?)

