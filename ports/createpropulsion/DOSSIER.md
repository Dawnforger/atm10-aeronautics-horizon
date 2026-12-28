# Dossier: Create Propulsion: Simulated (`createpropulsion`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/createpropulsion-1.1.5.jar`
- **SHA-512:** `6096c9c5cb220219a0b58b56f9fefd63f8b79a0967d326727b4206d62df1813da73956aeae2fa5b839160a1bb5af8e099726d12d2d93f10e5f157beb85bb9c52`
- **Size:** 1,707,765 bytes
- **Loader:** neoforge | **Version:** 1.1.5
- **License:** MIT License → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Sergey Feduk, Tronco_78, Bunting_chj, SSnowly, KyivSec
- **URL:** https://www.curseforge.com/minecraft/mc-mods/create-propulsion-simulated
- **Dependencies:** computercraft, create, createbigcannons, createdieselgenerators, immersiveengineering, jei, mekanism, mekanismgenerators, northstar, rocketnautics, sable, sablecompanion, stellaris, tfmg
- **Totals:** 344 classes, 33 blockstates, 51 item models, 276 en_us lang keys

## Description

A mod that adds propulsion and fuel systems to Create with Sable-focused moving structure support.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/ad_astra/`**: `tags`: 1
- **`data/c/`**: `tags`: 25
- **`data/create/`**: `tags`: 4, `recipe`: 1
- **`data/createpropulsion/`**: `recipe`: 47, `loot_table`: 24, `thruster_fuels`: 24, `loot_tables`: 13, `solid_thruster_fuels`: 13, `worldgen`: 8, `advancement`: 5, `neoforge`: 4, `tags`: 2, `assembly_blacklist`: 1, `coral_generator_fuels`: 1, `damage_type`: 1
- **`data/minecraft/`**: `tags`: 4, `atmospheres`: 3
- **`data/sable/`**: `tags`: 8

## Asset Inventory (`assets/`)

- **`assets/createpropulsion/`**: `models`: 222, `textures`: 118, `blockstates`: 33, `ponder`: 12, `lang`: 9, `sounds`: 7, `shaders`: 5, `particles`: 4, `pinwheel`: 3, `simulated`: 2, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 21
- `minecraft:crafting_shapeless`: 6
- `minecraft:smelting`: 5
- `create:crushing`: 4
- `create:mixing`: 3
- `create:splashing`: 2
- `minecraft:blasting`: 2
- `create:cutting`: 1
- `create:deploying`: 1
- `create:item_application`: 1
- `create:pressing`: 1
- `minecraft:stonecutting`: 1

## Top Java Packages

- `dev.propulsionteam.propulsionsimulated.content.thruster` (40 classes)
- `dev.propulsionteam.propulsionsimulated.content.platinum` (23 classes)
- `dev.propulsionteam.propulsionsimulated.registries` (22 classes)
- `dev.propulsionteam.propulsionsimulated.client.render.plume` (17 classes)
- `dev.propulsionteam.propulsionsimulated.compat.computercraft` (15 classes)
- `dev.propulsionteam.propulsionsimulated.content.tilt_adapter` (14 classes)
- `dev.propulsionteam.propulsionsimulated.ponder` (12 classes)
- `dev.propulsionteam.propulsionsimulated.content.thruster.thruster.creative_thruster` (10 classes)
- `dev.propulsionteam.propulsionsimulated.content.thruster.vector_thruster` (10 classes)
- `dev.propulsionteam.propulsionsimulated.content.wing` (10 classes)
- `dev.propulsionteam.propulsionsimulated.events` (10 classes)
- `dev.propulsionteam.propulsionsimulated.utility` (10 classes)
- `dev.propulsionteam.propulsionsimulated.assemblerstick.item` (7 classes)
- `dev.propulsionteam.propulsionsimulated.content.heat.engine` (7 classes)
- `dev.propulsionteam.propulsionsimulated.content.redstone_transmission` (7 classes)
- `dev.createpropulsionsimulated.client.sound` (6 classes)
- `dev.propulsionteam.propulsionsimulated.content.heat` (6 classes)
- `dev.propulsionteam.propulsionsimulated.content.thruster.ion_thruster` (6 classes)
- `dev.propulsionteam.propulsionsimulated.debug` (6 classes)
- `dev.propulsionteam.propulsionsimulated.client.tooltip` (5 classes)

## Key Java Classes (Sample)

### events
- `dev/propulsionteam/propulsionsimulated/assemblerstick/interaction/AssemblerStickInteractionHandler`
- `dev/propulsionteam/propulsionsimulated/client/tooltip/TooltipHandler`
- `dev/propulsionteam/propulsionsimulated/content/heat/burners/liquid/PassthroughFluidHandler`
- `dev/propulsionteam/propulsionsimulated/content/thruster/solid_fuel_thruster/SolidFuelThrusterItemHandler`
- `dev/propulsionteam/propulsionsimulated/content/thruster/vector_thruster/VectorRedstoneLinkHandler`
- `dev/propulsionteam/propulsionsimulated/content/tilt_adapter/AdvancedTiltAdapterValueSettingsHandler`
- `dev/propulsionteam/propulsionsimulated/events/CapabilityEventHandler`
- `dev/propulsionteam/propulsionsimulated/events/ForgeClientEvents`
- `dev/propulsionteam/propulsionsimulated/events/ForgeEvents`
- `dev/propulsionteam/propulsionsimulated/events/ModCapabilityEvents`
- `dev/propulsionteam/propulsionsimulated/events/ModClientEvents`
- `dev/propulsionteam/propulsionsimulated/events/ModSetupEvents`
- `dev/propulsionteam/propulsionsimulated/events/PropulsionModConfigEvents`
- `dev/propulsionteam/propulsionsimulated/mixin/BasinBlockEntityMixin`
- `dev/propulsionteam/propulsionsimulated/mixin/client/CreativeModeInventoryScreenMixin`
- `dev/propulsionteam/propulsionsimulated/mixin/client/SimulatedCreativeTabMixin`
- `dev/propulsionteam/propulsionsimulated/mixin/CreativeModeTabMixin`
- `dev/propulsionteam/propulsionsimulated/mixin/FluidShellProjectileMixin`
- `dev/propulsionteam/propulsionsimulated/mixin/plugin/MixinIf`
- `dev/propulsionteam/propulsionsimulated/mixin/plugin/PropulsionMixinPlugin`
- `dev/propulsionteam/propulsionsimulated/mixin/SchematicPlacePacketMixin`
- `dev/propulsionteam/propulsionsimulated/registries/PropulsionSoundEvents`
- `dev/propulsionteam/propulsionsimulated/utility/burners/BurnerFuelItemHandler`
- `dev/propulsionteam/propulsionsimulated/utility/MultiFluidHandler`

### items
- `dev/propulsionteam/propulsionsimulated/assemblerstick/item/AssemblerStickItem`
- `dev/propulsionteam/propulsionsimulated/assemblerstick/item/AutoGlueItem`
- `dev/propulsionteam/propulsionsimulated/assemblerstick/item/ContraptionRemoverItem`
- `dev/propulsionteam/propulsionsimulated/assemblerstick/item/CreateStyleTooltipItem`
- `dev/propulsionteam/propulsionsimulated/assemblerstick/item/GluedContraptionClonerItem`
- `dev/propulsionteam/propulsionsimulated/assemblerstick/item/GluedContraptionMoverItem`
- `dev/propulsionteam/propulsionsimulated/assemblerstick/item/ModItems`
- `dev/propulsionteam/propulsionsimulated/registries/PropulsionItems`

### block_entities
- `dev/propulsionteam/propulsionsimulated/content/cable/fe/FeCableBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/cable/hub/CableHubBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/cable/relay/CableRelayBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/heat/burners/AbstractBurnerBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/heat/burners/liquid/LiquidBurnerBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/heat/burners/solid/SolidBurnerBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/heat/engine/StirlingEngineBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/platinum/CoralGeneratorBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/platinum/PlatinumFluidTankBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/platinum/PlatinumFluidVesselBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/redstone_converter/RedstoneConverterBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/redstone_transmission/RedstoneTransmissionBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/thruster/AbstractThrusterBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/thruster/ion_thruster/IonThrusterBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/thruster/solid_fuel_thruster/SolidFuelThrusterBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/thruster/thruster/creative_thruster/CreativeThrusterBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/thruster/thruster/ThrusterBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/thruster/vector_thruster/creative_vector_thruster/CreativeVectorThrusterBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/thruster/vector_thruster/liquid_vector_thruster/LiquidVectorThrusterBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/thruster/vector_thruster/VectorThrusterBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/tilt_adapter/AdvancedTiltAdapterBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/tilt_adapter/TiltAdapterBlockEntity`
- `dev/propulsionteam/propulsionsimulated/content/wing/PropulsionCopycatWingBlockEntity`
- `dev/propulsionteam/propulsionsimulated/mixin/BasinBlockEntityMixin`

### config
- `dev/propulsionteam/propulsionsimulated/events/PropulsionModConfigEvents`
- `dev/propulsionteam/propulsionsimulated/PropulsionConfig`

### network
- `dev/propulsionteam/propulsionsimulated/mixin/SchematicPlacePacketMixin`
- `dev/propulsionteam/propulsionsimulated/network/PropulsionPackets`
- `dev/propulsionteam/propulsionsimulated/network/SyncSolidThrusterFuelsPacket`
- `dev/propulsionteam/propulsionsimulated/network/SyncThrusterFuelsPacket`

### blocks
- `dev/propulsionteam/propulsionsimulated/registries/PropulsionBlocks`

### commands
- `dev/propulsionteam/propulsionsimulated/registries/PropulsionCommands`

