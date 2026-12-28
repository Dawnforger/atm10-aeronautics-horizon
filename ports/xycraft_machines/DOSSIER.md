# Dossier: XyCraft Machines (`xycraft_machines`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/xycraft_machines-0.7.53.jar`
- **SHA-512:** `a1c9e73bac33462ac3829041cb5eb8ecd671e7fe1be1d5ac8d62fe079f8e8e4a6a079113949e0507491c758376e767dca5ded86831de596f50c4be9173396eb7`
- **Size:** 3,056,398 bytes
- **Loader:** neoforge | **Version:** 0.7.53
- **License:** All rights reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** Soaryn
- **URL:** https://github.com/Soaryn/XyCraftTracker/issues
- **Dependencies:** xycraft_core, xycraft_world
- **Totals:** 505 classes, 44 blockstates, 112 item models, 225 en_us lang keys

## Description

Provides an assortment of machines, utilities and a unique power-net that was started over a decade ago. Do you like building tanks out of random blocks? Perhaps you enjoy lasers? Or even having a modular set of armor? Then XyCraft Machines may be for you!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/ae2/`**: `tags`: 3
- **`data/c/`**: `tags`: 21
- **`data/create/`**: `tags`: 3
- **`data/minecraft/`**: `tags`: 3, `advancement`: 1, `recipe`: 1
- **`data/neoforge/`**: `loot_modifiers`: 1
- **`data/xycraft/`**: `recipe`: 182, `advancement`: 39, `tags`: 15
- **`data/xycraft_machines/`**: `recipe`: 48, `loot_table`: 37, `loot_modifiers`: 1

## Asset Inventory (`assets/`)

- **`assets/minecraft/`**: `textures`: 1
- **`assets/xycraft_machines/`**: `models`: 316, `textures`: 265, `blockstates`: 44, `sounds`: 5, `lang`: 2, `sounds.json`: 1

## Recipe Types

- `xycraft_machines:extractor`: 113
- `minecraft:crafting_shaped`: 29
- `minecraft:crafting_shapeless`: 10
- `xycraft_machines:refinery`: 10
- `mekanism:enriching`: 9
- `xycraft_machines:solidifier`: 7
- `xycraft_machines:blender`: 6
- `xycraft_machines:ore_tap`: 5
- `xycraft_machines:ark_melter`: 4
- `mekanism:compressing`: 4
- `mekanism:purifying`: 4
- `mekanism:injecting`: 4
- `xycraft_machines:centrifuge`: 3
- `xycraft_machines:crusher`: 3
- `mekanism:dissolution`: 3
- `xycraft_machines:isolator`: 2
- `mekanism:crushing`: 2
- `mekanism:combining`: 2
- `minecraft:smithing_transform`: 1
- `xycraft_machines:atmospheric_vacuum`: 1
- `xycraft_machines:buildings`: 1
- `xycraft_machines:cry_chamber`: 1
- `xycraft_machines:fluid_tank_drain`: 1
- `xycraft_machines:fluid_tank_fill`: 1
- `xycraft_machines:squasher`: 1

## Top Java Packages

- `tv.soaryn.xycraft.machines.content.registries` (34 classes)
- `tv.soaryn.xycraft.machines.content.blocks` (23 classes)
- `tv.soaryn.xycraft.machines.network` (21 classes)
- `tv.soaryn.xycraft.machines.gui` (19 classes)
- `tv.soaryn.xycraft.machines.content.attachments` (18 classes)
- `tv.soaryn.xycraft.machines.content.systems.multiblocks` (18 classes)
- `tv.soaryn.xycraft.machines.content.systems` (17 classes)
- `tv.soaryn.xycraft.machines.content.multiblock.producers` (14 classes)
- `tv.soaryn.xycraft.machines.content.multiblock.tank` (14 classes)
- `tv.soaryn.xycraft.machines.client.render` (13 classes)
- `tv.soaryn.xycraft.machines.content.blocks.pipe` (13 classes)
- `tv.soaryn.xycraft.machines.compat.mekanism.content.blocks` (12 classes)
- `tv.soaryn.xycraft.machines.compat.viewers.jei.categories` (10 classes)
- `tv.soaryn.xycraft.machines.content.xynergy` (10 classes)
- `tv.soaryn.xycraft.machines.datagen` (10 classes)
- `tv.soaryn.xycraft.machines.compat.viewers.jei` (9 classes)
- `tv.soaryn.xycraft.machines.content.blocks.multiblock` (9 classes)
- `tv.soaryn.xycraft.machines.compat.viewers.jade` (8 classes)
- `tv.soaryn.xycraft.machines.content.items.modular.proto.modules.gauntlet` (8 classes)
- `tv.soaryn.xycraft.machines.content.recipes.fluid` (8 classes)

## Key Java Classes (Sample)

### events
- `tv/soaryn/xycraft/machines/client/multiblock/ClientTankEventHandler`
- `tv/soaryn/xycraft/machines/compat/mekanism/DummyChemicalHandler`
- `tv/soaryn/xycraft/machines/compat/mekanism/VoidChemicalHandler`
- `tv/soaryn/xycraft/machines/compat/viewers/emi/transfer/FabricatorTransferHandler`
- `tv/soaryn/xycraft/machines/compat/viewers/jei/FabricatorTransferHandler`
- `tv/soaryn/xycraft/machines/compat/viewers/jei/GhostSlotHandler`
- `tv/soaryn/xycraft/machines/content/blocks/pipe/objects/DummyFluidHandler`
- `tv/soaryn/xycraft/machines/content/blocks/pipe/PipeBlockClientEvents`
- `tv/soaryn/xycraft/machines/content/blocks/pipe/QuickRemoveEvents`
- `tv/soaryn/xycraft/machines/content/items/modular/proto/modules/gauntlet/logic/BreakBlockGauntletEvent`
- `tv/soaryn/xycraft/machines/content/items/XynergyNodeEvent`
- `tv/soaryn/xycraft/machines/content/multiblock/pipes/EnergyPipeEventSystem`
- `tv/soaryn/xycraft/machines/content/multiblock/pipes/FluidPipeEventSystem`
- `tv/soaryn/xycraft/machines/content/multiblock/tank/MultiTankItemHandlerIOBehavior`
- `tv/soaryn/xycraft/machines/mixins/LevelLightEngineMixin`
- `tv/soaryn/xycraft/machines/mixins/LightEngineMixin`
- `tv/soaryn/xycraft/machines/mixins/PlayerDestroyBlockMixin`
- `tv/soaryn/xycraft/machines/mixins/ServerFlightHandlingMixin`
- `tv/soaryn/xycraft/machines/utils/mixins/ILevelLightEngineMix`
- `tv/soaryn/xycraft/machines/utils/mixins/ILightMixinInterface`

### config
- `tv/soaryn/xycraft/machines/config/MachinesServerConfig`

### block_entities
- `tv/soaryn/xycraft/machines/content/blocks/balloonstake/BalloonStakeBlockEntity`
- `tv/soaryn/xycraft/machines/content/blocks/collector/CollectorBlockEntity`
- `tv/soaryn/xycraft/machines/content/blocks/extractor/ExtractorBlockEntity`
- `tv/soaryn/xycraft/machines/content/blocks/multiblock/TankMemberBlockEntity`
- `tv/soaryn/xycraft/machines/content/blocks/pipe/objects/EnergyPipeBlockEntity`
- `tv/soaryn/xycraft/machines/content/blocks/pipe/objects/FluidPipeBlockEntity`
- `tv/soaryn/xycraft/machines/content/blocks/pipe/PipeBlockEntity`

### commands
- `tv/soaryn/xycraft/machines/content/commands/BuildCommand`
- `tv/soaryn/xycraft/machines/content/registries/MachinesCommands`

### menus_screens
- `tv/soaryn/xycraft/machines/gui/BufferMenu`
- `tv/soaryn/xycraft/machines/gui/BufferUI`
- `tv/soaryn/xycraft/machines/gui/ChargerMenu`
- `tv/soaryn/xycraft/machines/gui/ChargerUI`
- `tv/soaryn/xycraft/machines/gui/CollectorMenu`
- `tv/soaryn/xycraft/machines/gui/CollectorUI`
- `tv/soaryn/xycraft/machines/gui/EngineeringTableMenu`
- `tv/soaryn/xycraft/machines/gui/EngineeringTableUI`
- `tv/soaryn/xycraft/machines/gui/FabricatorMenu`
- `tv/soaryn/xycraft/machines/gui/FabricatorUI`
- `tv/soaryn/xycraft/machines/gui/ProtoMenu`
- `tv/soaryn/xycraft/machines/gui/ProtoUI`
- `tv/soaryn/xycraft/machines/gui/SoarynBoxMenu`
- `tv/soaryn/xycraft/machines/gui/SoarynBoxUI`
- `tv/soaryn/xycraft/machines/gui/TankMenu`
- `tv/soaryn/xycraft/machines/gui/TankUI`

### network
- `tv/soaryn/xycraft/machines/network/CBClientTankSyncPacket`
- `tv/soaryn/xycraft/machines/network/CBCollectorAbsorbedPacket`
- `tv/soaryn/xycraft/machines/network/CBFlareRemovalPacket`
- `tv/soaryn/xycraft/machines/network/CBFlareUpdatePacket`
- `tv/soaryn/xycraft/machines/network/CBFluidPipeGraphUpdatePacket`
- `tv/soaryn/xycraft/machines/network/CBHardenBlockPacket`
- `tv/soaryn/xycraft/machines/network/CBLightVolumePacket`
- `tv/soaryn/xycraft/machines/network/CBPipeGraphFormPacket`
- `tv/soaryn/xycraft/machines/network/CBPipeGraphRemovePacket`
- `tv/soaryn/xycraft/machines/network/CBPipeGraphRemovePipePacket`
- `tv/soaryn/xycraft/machines/network/CBPipeUpdatePacket`
- `tv/soaryn/xycraft/machines/network/CBPowerCoreRemovalPacket`
- `tv/soaryn/xycraft/machines/network/CBPowerCoreUpdatePacket`
- `tv/soaryn/xycraft/machines/network/CBTankFluidUpdatePacket`
- `tv/soaryn/xycraft/machines/network/CBTankFormPacket`
- `tv/soaryn/xycraft/machines/network/CBTankUnformPacket`
- `tv/soaryn/xycraft/machines/network/CBVoidParticlePacket`
- `tv/soaryn/xycraft/machines/network/CBXynergyLaserEdgePacket`
- `tv/soaryn/xycraft/machines/network/SBOpenTankMenu`
- `tv/soaryn/xycraft/machines/network/TerrainParticleClient`

