# Dossier: Draconic Evolution (`draconicevolution`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/Draconic-Evolution-1.21.1-3.1.4.633.jar`
- **SHA-512:** `9740f5750a916db8927d8051430b49eba9ebc37e5545aef09b83872a561a721e7eb8fed82e6ed2aad15ba016d6f8ea2ce566a5cafacc4a2879239119cdbaff31`
- **Size:** 6,046,229 bytes
- **Loader:** neoforge | **Version:** 3.1.4.633
- **License:** CoFH \ → **Policy:** `ARR_USE_JAR`
- **Authors:** brandon3055
- **URL:** -
- **Dependencies:** brandonscore, codechickenlib, computercraft
- **Totals:** 682 classes, 51 blockstates, 182 item models, 735 en_us lang keys

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 19
- **`data/curios/`**: `tags`: 2
- **`data/draconicevolution/`**: `recipe`: 179, `loot_table`: 51, `damage_type`: 14, `tags`: 13, `worldgen`: 10, `multiblocks`: 8, `curios`: 6, `neoforge`: 5, `enchantment`: 1, `scripts`: 1
- **`data/forge/`**: `tags`: 18
- **`data/minecraft/`**: `tags`: 19

## Asset Inventory (`assets/`)

- **`assets/draconicevolution/`**: `textures`: 444, `models`: 280, `blockstates`: 51, `shaders`: 50, `sounds`: 27, `lang`: 15, `particles`: 10, `atlases`: 2, `sounds.json`: 1
- **`assets/minecraft/`**: `atlases`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 119
- `draconicevolution:fusion_crafting`: 39
- `minecraft:crafting_shapeless`: 18
- `minecraft:smelting`: 3

## Top Java Packages

- `com.brandon3055.draconicevolution.client.render.item` (60 classes)
- `com.brandon3055.draconicevolution.client.gui` (37 classes)
- `com.brandon3055.draconicevolution.client.render.particle` (34 classes)
- `com.brandon3055.draconicevolution.blocks.tileentity` (33 classes)
- `com.brandon3055.draconicevolution.inventory` (27 classes)
- `com.brandon3055.draconicevolution.api.modules.lib` (24 classes)
- `com.brandon3055.draconicevolution.client.render.tile` (22 classes)
- `com.brandon3055.draconicevolution.client.render.effect` (21 classes)
- `com.brandon3055.draconicevolution.init` (20 classes)
- `com.brandon3055.draconicevolution.blocks` (20 classes)
- `com.brandon3055.draconicevolution.items.equipment` (19 classes)
- `com.brandon3055.draconicevolution.api.modules.data` (18 classes)
- `com.brandon3055.draconicevolution.blocks.reactor.tileentity` (17 classes)
- `com.brandon3055.draconicevolution.api.modules.entities` (16 classes)
- `com.brandon3055.draconicevolution.entity.guardian.control` (16 classes)
- `com.brandon3055.draconicevolution.datagen` (16 classes)
- `com.brandon3055.draconicevolution.blocks.machines` (16 classes)
- `com.brandon3055.draconicevolution.api.crafting` (12 classes)
- `com.brandon3055.draconicevolution.client.gui.modular.itemconfig` (12 classes)
- `com.brandon3055.draconicevolution.api.config` (11 classes)

## Key Java Classes (Sample)

### items
- `com/brandon3055/draconicevolution/client/render/item/RenderItemEnergyCrystal`
- `com/brandon3055/draconicevolution/client/render/item/RenderModularSword`
- `com/brandon3055/draconicevolution/client/render/item/RenderModularBow`
- `com/brandon3055/draconicevolution/client/render/item/RenderItemEnderEnergyManipulator`
- `com/brandon3055/draconicevolution/client/render/item/RenderModularStaff`
- `com/brandon3055/draconicevolution/client/render/item/RenderItemReactorComponent`
- `com/brandon3055/draconicevolution/client/render/item/RenderItemStabilizedSpawner`
- `com/brandon3055/draconicevolution/client/render/item/RenderItemMobSoul`
- `com/brandon3055/draconicevolution/client/render/item/RenderModularShovel`
- `com/brandon3055/draconicevolution/client/render/item/RenderItemDraconiumChest`
- `com/brandon3055/draconicevolution/client/render/item/RenderModularChestpiece`
- `com/brandon3055/draconicevolution/client/render/item/RenderModularHoe`
- `com/brandon3055/draconicevolution/client/render/item/RenderItemChaosShard`
- `com/brandon3055/draconicevolution/client/render/item/RenderModularAxe`
- `com/brandon3055/draconicevolution/client/render/item/ToolRenderBase`
- `com/brandon3055/draconicevolution/client/render/item/RenderModularPickaxe`

### blocks

### events
- `com/brandon3055/draconicevolution/handlers/ModularArmorEventHandler`
- `com/brandon3055/draconicevolution/handlers/DEEventHandler`
- `com/brandon3055/draconicevolution/handlers/dislocator/DislocatorTarget`
- `com/brandon3055/draconicevolution/handlers/dislocator/EntityTarget`
- `com/brandon3055/draconicevolution/handlers/dislocator/PlayerTarget`
- `com/brandon3055/draconicevolution/handlers/dislocator/TileTarget`
- `com/brandon3055/draconicevolution/handlers/dislocator/GroundTarget`
- `com/brandon3055/draconicevolution/handlers/dislocator/DislocatorSaveData`
- `com/brandon3055/draconicevolution/handlers/BinderHandler`
- `com/brandon3055/draconicevolution/handlers/DESounds`
- `com/brandon3055/draconicevolution/handlers/EntityAttributeHandler`
- `com/brandon3055/draconicevolution/handlers/ModuleEventHandler`
- `com/brandon3055/draconicevolution/handlers/LootEventHandler`
- `com/brandon3055/draconicevolution/mixin/TheEndBiomeSourceMixin`
- `com/brandon3055/draconicevolution/mixin/PlayerModelMixin`
- `com/brandon3055/draconicevolution/mixin/EndIslandDensityFunctionMixin`
- `com/brandon3055/draconicevolution/mixin/CapeLayerMixin`
- `com/brandon3055/draconicevolution/mixin/ServerEntityMixin`
- `com/brandon3055/draconicevolution/api/event/ModularItemInitEvent`
- `com/brandon3055/draconicevolution/api/event/ModularEnergyItemInitEvent`
- `com/brandon3055/draconicevolution/api/modules/entities/logic/TreeHarvestHandler`
- `com/brandon3055/draconicevolution/api/modules/entities/logic/IHarvestHandler`
- `com/brandon3055/draconicevolution/api/modules/entities/logic/ForestHarvestHandler`
- `com/brandon3055/draconicevolution/integration/computers/ComputerCraftCompatEventHandler`
- `com/brandon3055/draconicevolution/datagen/DataGenEventHandler`

### config
- `com/brandon3055/draconicevolution/DEOldConfig`
- `com/brandon3055/draconicevolution/api/config/BooleanProperty`
- `com/brandon3055/draconicevolution/api/config/IntegerProperty`
- `com/brandon3055/draconicevolution/api/config/ConfigProperty`
- `com/brandon3055/draconicevolution/api/config/DecimalProperty`
- `com/brandon3055/draconicevolution/DEConfig`
- `com/brandon3055/draconicevolution/inventory/ConfigurableItemMenu`
- `com/brandon3055/draconicevolution/client/gui/modular/itemconfig/PropertyData`
- `com/brandon3055/draconicevolution/client/gui/modular/itemconfig/PropertyContainer`
- `com/brandon3055/draconicevolution/client/gui/modular/itemconfig/ItemConfigDataHandler`
- `com/brandon3055/draconicevolution/client/gui/modular/itemconfig/PropertyElement`
- `com/brandon3055/draconicevolution/client/gui/modular/itemconfig/ConfigurableItemGui`

### entities
- `com/brandon3055/draconicevolution/entity/projectile/DraconicArrowEntity`
- `com/brandon3055/draconicevolution/entity/guardian/DraconicGuardianEntity`
- `com/brandon3055/draconicevolution/entity/guardian/GuardianFightManager`
- `com/brandon3055/draconicevolution/entity/guardian/control/CoverFirePhase`
- `com/brandon3055/draconicevolution/entity/guardian/control/ShockwavePhase`
- `com/brandon3055/draconicevolution/entity/guardian/control/DyingPhase`
- `com/brandon3055/draconicevolution/entity/guardian/control/ChargingPlayerPhase`
- `com/brandon3055/draconicevolution/entity/guardian/control/StartPhase`
- `com/brandon3055/draconicevolution/entity/guardian/control/GroundEffectPhase`
- `com/brandon3055/draconicevolution/entity/guardian/control/LaserBeamPhase`
- `com/brandon3055/draconicevolution/entity/guardian/control/PhaseManager`
- `com/brandon3055/draconicevolution/entity/guardian/control/ChargeUpPhase`
- `com/brandon3055/draconicevolution/entity/guardian/control/HoverPhase`
- `com/brandon3055/draconicevolution/entity/guardian/control/BombardPlayerPhase`
- `com/brandon3055/draconicevolution/entity/guardian/control/PhaseType`
- `com/brandon3055/draconicevolution/entity/guardian/control/ArialBombardPhase`
- `com/brandon3055/draconicevolution/entity/guardian/control/Phase`
- `com/brandon3055/draconicevolution/entity/guardian/control/ApproachPositionPhase`
- `com/brandon3055/draconicevolution/entity/guardian/control/IPhase`
- `com/brandon3055/draconicevolution/entity/guardian/DraconicGuardianPartEntity`
- `com/brandon3055/draconicevolution/entity/guardian/GuardianProjectileEntity`
- `com/brandon3055/draconicevolution/entity/guardian/GuardianWither`
- `com/brandon3055/draconicevolution/entity/guardian/GuardianSpawnState`
- `com/brandon3055/draconicevolution/entity/ProcessChaosImplosion`
- `com/brandon3055/draconicevolution/entity/GuardianCrystalEntity`

### block_entities
- `com/brandon3055/draconicevolution/entity/guardian/GuardianProjectileEntity`
- `com/brandon3055/draconicevolution/client/render/tile/RenderTileEntityDetector`
- `com/brandon3055/draconicevolution/blocks/energynet/tileentity/TileCrystalRelay`
- `com/brandon3055/draconicevolution/blocks/energynet/tileentity/TileCrystalWirelessIO`
- `com/brandon3055/draconicevolution/blocks/energynet/tileentity/TileCrystalDirectIO`
- `com/brandon3055/draconicevolution/blocks/energynet/tileentity/TileCrystalBase`
- `com/brandon3055/draconicevolution/blocks/tileentity/TileEntityDetector`
- `com/brandon3055/draconicevolution/blocks/tileentity/TileDisenchanter`
- `com/brandon3055/draconicevolution/blocks/tileentity/TileCreativeOPCapacitor`
- `com/brandon3055/draconicevolution/blocks/tileentity/TileFusionCraftingCore`
- `com/brandon3055/draconicevolution/blocks/tileentity/StabilizedSpawnerLogic`
- `com/brandon3055/draconicevolution/blocks/tileentity/MultiBlockController`
- `com/brandon3055/draconicevolution/blocks/tileentity/chest/RegionLogic`
- `com/brandon3055/draconicevolution/blocks/tileentity/chest/TileDraconiumChest`
- `com/brandon3055/draconicevolution/blocks/tileentity/chest/SmeltingLogic`
- `com/brandon3055/draconicevolution/blocks/tileentity/TileDislocatorReceptacle`
- `com/brandon3055/draconicevolution/blocks/tileentity/TileCelestialManipulator`
- `com/brandon3055/draconicevolution/blocks/tileentity/flowgate/TileFluxGate`
- `com/brandon3055/draconicevolution/blocks/tileentity/flowgate/TileFlowGate`
- `com/brandon3055/draconicevolution/blocks/tileentity/flowgate/TileFluidGate`
- `com/brandon3055/draconicevolution/blocks/tileentity/TileEnergyCoreStabilizer`
- `com/brandon3055/draconicevolution/blocks/tileentity/TileGrinder`
- `com/brandon3055/draconicevolution/blocks/tileentity/TileEnergyPylon`
- `com/brandon3055/draconicevolution/blocks/tileentity/TilePotentiometer`
- `com/brandon3055/draconicevolution/blocks/tileentity/TileRainSensor`

### commands
- `com/brandon3055/draconicevolution/command/DECommands`
- `com/brandon3055/draconicevolution/command/CommandKaboom`
- `com/brandon3055/draconicevolution/command/CommandRespawnGuardian`

### menus_screens
- `com/brandon3055/draconicevolution/client/gui/FusionCraftingCoreGui`
- `com/brandon3055/draconicevolution/client/gui/GrinderGui`
- `com/brandon3055/draconicevolution/client/gui/FlowGateGui`
- `com/brandon3055/draconicevolution/client/gui/ReactorGui`
- `com/brandon3055/draconicevolution/client/gui/DislocatorGui`
- `com/brandon3055/draconicevolution/client/gui/WhatsBrokenGui`
- `com/brandon3055/draconicevolution/client/gui/CelestialManipulatorGui`
- `com/brandon3055/draconicevolution/client/gui/DraconiumChestGui`
- `com/brandon3055/draconicevolution/client/gui/EntityDetectorGui`
- `com/brandon3055/draconicevolution/client/gui/DisenchanterGui`
- `com/brandon3055/draconicevolution/client/gui/ModuleGridPanel`
- `com/brandon3055/draconicevolution/client/gui/modular/ModularItemGui`
- `com/brandon3055/draconicevolution/client/gui/modular/itemconfig/PropertyData`
- `com/brandon3055/draconicevolution/client/gui/modular/itemconfig/PropertyContainer`
- `com/brandon3055/draconicevolution/client/gui/modular/itemconfig/ItemConfigDataHandler`
- `com/brandon3055/draconicevolution/client/gui/modular/itemconfig/PropertyElement`
- `com/brandon3055/draconicevolution/client/gui/modular/itemconfig/ConfigurableItemGui`
- `com/brandon3055/draconicevolution/client/gui/modular/SupportedModulesIcon`
- `com/brandon3055/draconicevolution/client/gui/ModuleGridRenderer`
- `com/brandon3055/draconicevolution/client/gui/EnergyCoreGui`
- `com/brandon3055/draconicevolution/client/gui/EnergyTransfuserGui`
- `com/brandon3055/draconicevolution/client/gui/GeneratorGui`

### network
- `com/brandon3055/draconicevolution/network/DraconicNetwork`
- `com/brandon3055/draconicevolution/network/CrystalUpdateBatcher`
- `com/brandon3055/draconicevolution/network/InputSync`
- `com/brandon3055/draconicevolution/network/ClientPacketHandler`
- `com/brandon3055/draconicevolution/network/ServerPacketHandler`

