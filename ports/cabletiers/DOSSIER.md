# Dossier: Cable Tiers (`cabletiers`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/cabletiers-neoforge-1.21.1-0.6.15.jar`
- **SHA-512:** `8c8befe94d36e44569a1328e4efb4f1750d4d83e31a5bef51cda2602cb89af9c2db5c7049dd7197f4747b858275ef959aa18b82c6a4ad515887bbbfd827ce225`
- **Size:** 1,521,914 bytes
- **Loader:** neoforge | **Version:** 1.21.1-0.6.15
- **License:** MIT → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Ultramega
- **URL:** https://www.curseforge.com/minecraft/mc-mods/cable-tiers
- **Dependencies:** refinedstorage, refinedtypes
- **Totals:** 262 classes, 388 blockstates, 392 item models, 190 en_us lang keys

## Description

Cable Tiers is an addon for Refined Storage which adds better Importer, Exporter, Constructor, Destructor, Disk Manipulator, Interface.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/cabletiers/`**: `recipe`: 405, `loot_table`: 388, `advancement`: 384, `tags`: 56
- **`data/minecraft/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/cabletiers/`**: `models`: 639, `blockstates`: 388, `textures`: 90, `lang`: 3

## Recipe Types

- `minecraft:crafting_shapeless`: 384
- `minecraft:crafting_shaped`: 21

## Top Java Packages

- `com.ultramega.cabletiers.common.autocrafting.autocrafter` (26 classes)
- `com.ultramega.cabletiers.common.constructordestructor` (22 classes)
- `com.ultramega.cabletiers.common.mixin` (19 classes)
- `com.ultramega.cabletiers.common.utils` (19 classes)
- `com.ultramega.cabletiers.common` (14 classes)
- `com.ultramega.cabletiers.common.storage.diskinterface` (14 classes)
- `com.ultramega.cabletiers.neoforge` (14 classes)
- `com.ultramega.cabletiers.common.exporter` (12 classes)
- `com.ultramega.cabletiers.common.advancedfilter` (11 classes)
- `com.ultramega.cabletiers.common.iface` (11 classes)
- `com.ultramega.cabletiers.common.importer` (9 classes)
- `com.ultramega.cabletiers.common.scheduling` (9 classes)
- `com.ultramega.cabletiers.neoforge.datagen` (9 classes)
- `com.ultramega.cabletiers.common.packet.s2c` (8 classes)
- `com.ultramega.cabletiers.common.registry` (8 classes)
- `com.ultramega.cabletiers.neoforge.storage.diskinterface` (7 classes)
- `com.ultramega.cabletiers.common.autocrafting.sidedinput` (6 classes)
- `com.ultramega.cabletiers.common.packet.c2s` (6 classes)
- `com.ultramega.cabletiers.common.storage` (5 classes)
- `com.ultramega.cabletiers.common.support` (5 classes)

## Key Java Classes (Sample)

### block_entities
- `com/ultramega/cabletiers/common/autocrafting/autocrafter/TieredAutocrafterBlockEntity`
- `com/ultramega/cabletiers/common/constructordestructor/AbstractTieredConstructorBlockEntity`
- `com/ultramega/cabletiers/common/constructordestructor/AbstractTieredDestructorBlockEntity`
- `com/ultramega/cabletiers/common/exporter/AbstractTieredExporterBlockEntity`
- `com/ultramega/cabletiers/common/iface/TieredInterfaceBlockEntity`
- `com/ultramega/cabletiers/common/importer/AbstractTieredImporterBlockEntity`
- `com/ultramega/cabletiers/common/mixin/MixinAbstractExternalStorageBlockEntity`
- `com/ultramega/cabletiers/common/mixin/MixinAutocrafterBlockEntity`
- `com/ultramega/cabletiers/common/mixin/MixinPatternGridBlockEntity`
- `com/ultramega/cabletiers/common/storage/AbstractTieredDiskContainerBlockEntity`
- `com/ultramega/cabletiers/common/storage/diskinterface/AbstractTieredDiskInterfaceBlockEntity`
- `com/ultramega/cabletiers/common/storage/diskinterface/AbstractTieredDiskInterfaceBlockEntityRenderer`
- `com/ultramega/cabletiers/common/storage/TieredDiskContainerBlockEntityTicker`
- `com/ultramega/cabletiers/common/support/AbstractTieredCableLikeBlockEntity`
- `com/ultramega/cabletiers/common/utils/BlockEntityProviders`
- `com/ultramega/cabletiers/common/utils/BlockEntityTierProvider`
- `com/ultramega/cabletiers/common/utils/BlockEntityTierTypeFactory`
- `com/ultramega/cabletiers/neoforge/constructordestructor/ForgeTieredConstructorBlockEntity`
- `com/ultramega/cabletiers/neoforge/constructordestructor/ForgeTieredDestructorBlockEntity`
- `com/ultramega/cabletiers/neoforge/exporter/ForgeTieredExporterBlockEntity`
- `com/ultramega/cabletiers/neoforge/importer/ForgeTieredImporterBlockEntity`
- `com/ultramega/cabletiers/neoforge/storage/diskinterface/ForgeTieredDiskInterfaceBlockEntity`
- `com/ultramega/cabletiers/neoforge/storage/diskinterface/TieredDiskInterfaceBlockEntityRendererImpl`

### config
- `com/ultramega/cabletiers/common/Config`
- `com/ultramega/cabletiers/common/DefaultConfig`
- `com/ultramega/cabletiers/neoforge/ConfigImpl`

### events
- `com/ultramega/cabletiers/common/mixin/InvokerAbstractTaskPattern`
- `com/ultramega/cabletiers/common/mixin/InvokerActionButton`
- `com/ultramega/cabletiers/common/mixin/InvokerLockMode`
- `com/ultramega/cabletiers/common/mixin/InvokerPatternGridContainerMenu`
- `com/ultramega/cabletiers/common/mixin/InvokerPatternTooltipCache`
- `com/ultramega/cabletiers/common/mixin/InvokerResourceContainerImpl`
- `com/ultramega/cabletiers/common/mixin/InvokerTaskImpl`
- `com/ultramega/cabletiers/common/mixin/MixinAbstractBaseBlock`
- `com/ultramega/cabletiers/common/mixin/MixinAbstractExternalStorageBlockEntity`
- `com/ultramega/cabletiers/common/mixin/MixinAutocrafterBlockEntity`
- `com/ultramega/cabletiers/common/mixin/MixinInnerValidatedSlot`
- `com/ultramega/cabletiers/common/mixin/MixinPatternGridBlockEntity`
- `com/ultramega/cabletiers/common/mixin/MixinPatternGridContainerMenu`
- `com/ultramega/cabletiers/common/mixin/MixinPatternGridScreen`
- `com/ultramega/cabletiers/common/mixin/MixinPatternItem`
- `com/ultramega/cabletiers/common/mixin/MixinProcessingPatternClientTooltipComponent`
- `com/ultramega/cabletiers/common/mixin/MixinProcessingPatternGridRenderer`
- `com/ultramega/cabletiers/common/mixin/MixinUpgradeDestinationClientTooltipComponent`
- `com/ultramega/cabletiers/common/mixin/package-info`
- `com/ultramega/cabletiers/neoforge/capability/ImprovedResourceContainerChemicalHandlerAdapter`
- `com/ultramega/cabletiers/neoforge/capability/ImprovedResourceContainerFluidHandlerAdapter`

### network
- `com/ultramega/cabletiers/common/packet/c2s/ChangeAdvancedResourceSlotPacket`
- `com/ultramega/cabletiers/common/packet/c2s/package-info`
- `com/ultramega/cabletiers/common/packet/c2s/RequestSidedResourcesPacket`
- `com/ultramega/cabletiers/common/packet/c2s/SetAdvancedFilterPacket`
- `com/ultramega/cabletiers/common/packet/c2s/SetSidedResourcesOnPatternGridBlockPacket`
- `com/ultramega/cabletiers/common/packet/c2s/TieredAutocrafterNameChangePacket`
- `com/ultramega/cabletiers/common/packet/s2c/ClearSidedResourceOnPatternGridMenuPacket`
- `com/ultramega/cabletiers/common/packet/s2c/package-info`
- `com/ultramega/cabletiers/common/packet/s2c/ReplaceSidedResourceOnPatternGridMenuPacket`
- `com/ultramega/cabletiers/common/packet/s2c/SetSidedResourcesOnPatternGridMenuPacket`
- `com/ultramega/cabletiers/common/packet/s2c/ShouldOpenAdvancedFilterPacket`
- `com/ultramega/cabletiers/common/packet/s2c/TieredAutocrafterLockedUpdatePacket`
- `com/ultramega/cabletiers/common/packet/s2c/TieredAutocrafterNameUpdatePacket`
- `com/ultramega/cabletiers/common/packet/s2c/UpdateAdvancedFilterPacket`

### blocks
- `com/ultramega/cabletiers/common/registry/Blocks`

### items
- `com/ultramega/cabletiers/common/registry/CreativeModeTabItems`
- `com/ultramega/cabletiers/common/registry/Items`

### recipes
- `com/ultramega/cabletiers/neoforge/datagen/recipe/package-info`
- `com/ultramega/cabletiers/neoforge/datagen/recipe/RecoloringRecipeProvider`

