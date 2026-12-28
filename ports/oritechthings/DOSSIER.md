# Dossier: Oritech Things (`oritechthings`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/oritechthings-0.0.48.jar`
- **SHA-512:** `a6276ba6e9e57c63d97ba520f37e798cf3c32e08ecbf418c27dc26c2a9b4b0cdc90302244a4ead09d81c56ca65946ca0a69a527c6d571cd63c63c201b881544f`
- **Size:** 400,005 bytes
- **Loader:** neoforge | **Version:** 0.0.48
- **License:** CC4.0 → **Policy:** `ARR_USE_JAR`
- **Authors:** Lumengrid,muroalparco,MtcLeo05,DevDyna,Sirios_dev
- **URL:** -
- **Dependencies:** oritech
- **Totals:** 82 classes, 52 blockstates, 55 item models, 138 en_us lang keys

## Description

Some additional things for Oritech mod.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/minecraft/`**: `worldgen`: 1, `tags`: 1
- **`data/oritechthings/`**: `recipe`: 59, `loot_table`: 53, `tags`: 16

## Asset Inventory (`assets/`)

- **`assets/oritechthings/`**: `models`: 108, `blockstates`: 52, `textures`: 12, `lang`: 5

## Recipe Types

- `oritech:atomic_forge`: 29
- `oritech:assembler`: 21
- `minecraft:crafting_shaped`: 6
- `minecraft:crafting_shapeless`: 3

## Top Java Packages

- `com.lumengrid.oritechthings.datagen` (13 classes)
- `com.lumengrid.oritechthings.util` (10 classes)
- `com.lumengrid.oritechthings.main` (9 classes)
- `com.lumengrid.oritechthings.mixin` (8 classes)
- `com.lumengrid.oritechthings.entity.custom` (5 classes)
- `com.lumengrid.oritechthings.block.custom` (5 classes)
- `com.lumengrid.oritechthings.event` (4 classes)
- `com.lumengrid.oritechthings.worldgen` (3 classes)
- `com.lumengrid.oritechthings.network.packet` (3 classes)
- `com.lumengrid.oritechthings.item` (3 classes)
- `com.lumengrid.oritechthings.client.screen` (3 classes)
- `com.lumengrid.oritechthings.client.screen.component` (3 classes)
- `com.lumengrid.oritechthings.entity.client` (2 classes)
- `com.lumengrid.oritechthings.item.custom` (2 classes)
- `com.lumengrid.oritechthings.menu` (2 classes)
- `com.lumengrid.oritechthings.api` (2 classes)
- `com.lumengrid.oritechthings.client.renderer` (2 classes)
- `com.lumengrid.oritechthings.entity` (1 classes)
- `com.lumengrid.oritechthings.network` (1 classes)
- `com.lumengrid.oritechthings.block` (1 classes)

## Key Java Classes (Sample)

### config
- `com/lumengrid/oritechthings/worldgen/ModConfiguredFeatures`
- `com/lumengrid/oritechthings/main/ConfigReloadListener`
- `com/lumengrid/oritechthings/main/ConfigLoader`

### blocks
- `com/lumengrid/oritechthings/block/ModBlocks`
- `com/lumengrid/oritechthings/block/custom/InfestedAmethystBlock`
- `com/lumengrid/oritechthings/block/custom/TierAddonBlock`
- `com/lumengrid/oritechthings/block/custom/AcceleratorMagneticFieldBlock`
- `com/lumengrid/oritechthings/block/custom/AcceleratorSpeedSensorBlock`

### items
- `com/lumengrid/oritechthings/item/ModItems`
- `com/lumengrid/oritechthings/item/AcceleratorMagneticFieldBlockItem`
- `com/lumengrid/oritechthings/item/ModCreativeModeTabs`
- `com/lumengrid/oritechthings/item/custom/AdvancedTargetDesignator`
- `com/lumengrid/oritechthings/item/custom/FramePlacer`

### entities
- `com/lumengrid/oritechthings/entity/ModEntities`
- `com/lumengrid/oritechthings/entity/custom/AcceleratorMagneticFieldBlockEntity`
- `com/lumengrid/oritechthings/entity/custom/TierAddonBlockEntity`
- `com/lumengrid/oritechthings/entity/custom/AcceleratorSpeedSensorBlockEntity`
- `com/lumengrid/oritechthings/entity/custom/AmethystFishEntity`
- `com/lumengrid/oritechthings/entity/client/AmethystFishModel`
- `com/lumengrid/oritechthings/entity/client/AmethystFishRenderer`

### block_entities
- `com/lumengrid/oritechthings/entity/custom/AcceleratorMagneticFieldBlockEntity`
- `com/lumengrid/oritechthings/entity/custom/TierAddonBlockEntity`
- `com/lumengrid/oritechthings/entity/custom/AcceleratorSpeedSensorBlockEntity`
- `com/lumengrid/oritechthings/mixin/AcceleratorControllerBlockEntityMixin`
- `com/lumengrid/oritechthings/client/renderer/AcceleratorSpeedSensorBlockEntityRender`

### network
- `com/lumengrid/oritechthings/network/ModNetwork`
- `com/lumengrid/oritechthings/network/packet/UpdateSpeedSensorC2SPacket`
- `com/lumengrid/oritechthings/network/packet/FramePlacerPacket`

### events
- `com/lumengrid/oritechthings/mixin/AcceleratorMotorTooltipMixin`
- `com/lumengrid/oritechthings/mixin/AcceleratorMotorBlockMixin`
- `com/lumengrid/oritechthings/mixin/DronePortEntityMixin`
- `com/lumengrid/oritechthings/mixin/AcceleratorControllerBlockEntityMixin`
- `com/lumengrid/oritechthings/mixin/AcceleratorMotorInteractionMixin`
- `com/lumengrid/oritechthings/mixin/AcceleratorParticleLogicMixin`
- `com/lumengrid/oritechthings/mixin/MachineAddonBlockMixin`
- `com/lumengrid/oritechthings/event/GameBusEvents`
- `com/lumengrid/oritechthings/event/GameBusClientEvents`
- `com/lumengrid/oritechthings/event/ModBusEvents`
- `com/lumengrid/oritechthings/event/RenderWorldLastEvent`

### menus_screens
- `com/lumengrid/oritechthings/menu/ModMenuTypes`
- `com/lumengrid/oritechthings/menu/AcceleratorSpeedSensorMenu`
- `com/lumengrid/oritechthings/client/screen/FramePlacerScreen`
- `com/lumengrid/oritechthings/client/screen/AcceleratorSpeedSensorScreen`
- `com/lumengrid/oritechthings/client/screen/ScreenOpener`
- `com/lumengrid/oritechthings/client/screen/component/CustomButton`
- `com/lumengrid/oritechthings/client/screen/component/Slider`
- `com/lumengrid/oritechthings/client/screen/component/ToggleButton`

