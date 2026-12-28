# Dossier: Advanced AE (`advanced_ae`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/AdvancedAE-1.6.12-1.21.1.jar`
- **SHA-512:** `ab61c57355649a967a0bcf6b9413cd6b62728d26e914543b3231eea33bde5571536bd589ae1ac026d46799711508c942284c3419e19ff5d5bf80f1045442f33a`
- **Size:** 4,791,255 bytes
- **Loader:** neoforge | **Version:** 1.6.12-1.21.1
- **License:** LGPL-3.0 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Pedroksl
- **URL:** https://github.com/pedroksl/AdvancedAE
- **Dependencies:** ae2, ae2addonlib, ae2wtlib, ae2wtlib_api, geckolib
- **Totals:** 291 classes, 17 blockstates, 67 item models, 246 en_us lang keys

## Description

An AE2 addon that adds a lot of utilities and quality of life.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/advanced_ae/`**: `recipe`: 104, `advancement`: 70, `loot_table`: 16, `curios`: 2, `tags`: 1
- **`data/ae2/`**: `tags`: 2
- **`data/c/`**: `tags`: 12
- **`data/curios/`**: `tags`: 2
- **`data/minecraft/`**: `tags`: 11

## Asset Inventory (`assets/`)

- **`assets/advanced_ae/`**: `textures`: 148, `models`: 110, `ae2guide`: 75, `lang`: 18, `blockstates`: 17, `geo`: 2, `animations`: 1
- **`assets/ae2/`**: `screens`: 18, `textures`: 12

## Recipe Types

- `minecraft:crafting_shaped`: 53
- `advanced_ae:reaction`: 19
- `minecraft:crafting_shapeless`: 14
- `ae2:inscriber`: 5
- `extendedae:crystal_assembler`: 4
- `minecraft:stonecutting`: 3
- `ae2wtlib:combine`: 3
- `mekanism:crushing`: 1
- `extendedae:circuit_cutter`: 1
- `ae2wtlib:upgrade`: 1

## Top Java Packages

- `net.pedroksl.advanced_ae.client.gui` (36 classes)
- `net.pedroksl.advanced_ae.gui` (22 classes)
- `net.pedroksl.advanced_ae.common.definitions` (17 classes)
- `net.pedroksl.advanced_ae.common.logic` (15 classes)
- `net.pedroksl.advanced_ae.common.helpers` (13 classes)
- `net.pedroksl.advanced_ae.client.renderer` (12 classes)
- `net.pedroksl.advanced_ae.network.packet` (12 classes)
- `net.pedroksl.advanced_ae.datagen` (11 classes)
- `net.pedroksl.advanced_ae.gui.quantumcomputer` (11 classes)
- `net.pedroksl.advanced_ae.common.items.armors` (9 classes)
- `net.pedroksl.advanced_ae.common.parts` (9 classes)
- `net.pedroksl.advanced_ae.common.items.upgrades` (8 classes)
- `net.pedroksl.advanced_ae.mixins` (8 classes)
- `net.pedroksl.advanced_ae.common.blocks` (7 classes)
- `net.pedroksl.advanced_ae.common.entities` (7 classes)
- `net.pedroksl.advanced_ae.recipes` (7 classes)
- `net.pedroksl.advanced_ae.common.inventory` (6 classes)
- `net.pedroksl.advanced_ae.gui.advpatternprovider` (6 classes)
- `net.pedroksl.advanced_ae.network.packet.quantumarmor` (6 classes)
- `net.pedroksl.advanced_ae.common.cluster` (5 classes)

## Key Java Classes (Sample)

### events
- `net/pedroksl/advanced_ae/client/AAEClientPlayerEvents`
- `net/pedroksl/advanced_ae/events/AAEEntityEvents`
- `net/pedroksl/advanced_ae/events/AAELivingEntityEvents`
- `net/pedroksl/advanced_ae/events/AAEPlayerEvents`
- `net/pedroksl/advanced_ae/mixins/AAEMixinPlugin`
- `net/pedroksl/advanced_ae/mixins/appflux/MixinAdvPatternProviderLogic`
- `net/pedroksl/advanced_ae/mixins/appflux/MixinAdvPatternProviderLogicHost`
- `net/pedroksl/advanced_ae/mixins/appflux/MixinAdvPatternProviderMenu`
- `net/pedroksl/advanced_ae/mixins/appflux/MixinAdvPatternProviderScreen`
- `net/pedroksl/advanced_ae/mixins/appflux/MixinSmallAdvPatternProviderScreen`
- `net/pedroksl/advanced_ae/mixins/client/BuiltInModelHooksAccessor`
- `net/pedroksl/advanced_ae/mixins/client/ModelBakeryMixin`
- `net/pedroksl/advanced_ae/mixins/cpu/MixinCraftingCPUMenu`
- `net/pedroksl/advanced_ae/mixins/cpu/MixinCraftingService`
- `net/pedroksl/advanced_ae/mixins/MixinContainerPatternModifier`
- `net/pedroksl/advanced_ae/mixins/MixinEncodedPatternItem`
- `net/pedroksl/advanced_ae/mixins/MixinIOBusPartInvoker`
- `net/pedroksl/advanced_ae/mixins/MixinLivingEntity`
- `net/pedroksl/advanced_ae/mixins/MixinPatternEncodingLogic`
- `net/pedroksl/advanced_ae/mixins/MixinPatternEncodingTermMenu`
- `net/pedroksl/advanced_ae/mixins/MixinPatternProviderLogic`
- `net/pedroksl/advanced_ae/network/AAENetworkHandler`

### menus_screens
- `net/pedroksl/advanced_ae/client/gui/AdvancedIOBusScreen`
- `net/pedroksl/advanced_ae/client/gui/AdvPatternEncoderScreen`
- `net/pedroksl/advanced_ae/client/gui/AdvPatternProviderScreen`
- `net/pedroksl/advanced_ae/client/gui/AutoCrafterContainerRecord`
- `net/pedroksl/advanced_ae/client/gui/ImportExportBusScreen`
- `net/pedroksl/advanced_ae/client/gui/PatternSlot`
- `net/pedroksl/advanced_ae/client/gui/PortableWorkbenchScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumArmorConfigScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumArmorFilterConfigScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumArmorFilterScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumArmorMagnetScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumArmorNumInputConfigScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumArmorStyleConfigScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumArmorTintScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumComputerScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumCrafterConfigPatternScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumCrafterScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumCrafterTermScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumCrafterWirelessTermScreen`
- `net/pedroksl/advanced_ae/client/gui/ReactionChamberScreen`
- `net/pedroksl/advanced_ae/client/gui/SmallAdvPatternProviderScreen`
- `net/pedroksl/advanced_ae/client/gui/StockExportBusScreen`
- `net/pedroksl/advanced_ae/client/gui/widgets/AAEIcon`
- `net/pedroksl/advanced_ae/client/gui/widgets/AAESettingToggleButton`
- `net/pedroksl/advanced_ae/client/gui/widgets/DirectionInputButton`

### config
- `net/pedroksl/advanced_ae/client/gui/QuantumArmorConfigScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumArmorFilterConfigScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumArmorNumInputConfigScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumArmorStyleConfigScreen`
- `net/pedroksl/advanced_ae/client/gui/QuantumCrafterConfigPatternScreen`
- `net/pedroksl/advanced_ae/common/definitions/AAEConfig`
- `net/pedroksl/advanced_ae/gui/QuantumArmorConfigMenu`
- `net/pedroksl/advanced_ae/gui/QuantumArmorFilterConfigMenu`
- `net/pedroksl/advanced_ae/gui/QuantumArmorNumInputConfigMenu`
- `net/pedroksl/advanced_ae/gui/QuantumArmorStyleConfigMenu`
- `net/pedroksl/advanced_ae/gui/QuantumCrafterConfigPatternMenu`
- `net/pedroksl/advanced_ae/network/packet/AAEConfigButtonPacket`
- `net/pedroksl/advanced_ae/network/packet/PatternConfigServerUpdatePacket`

### block_entities
- `net/pedroksl/advanced_ae/client/renderer/AAEBlockEntityRenderHelper`
- `net/pedroksl/advanced_ae/common/entities/AdvCraftingBlockEntity`

### blocks
- `net/pedroksl/advanced_ae/common/definitions/AAEBlocks`

### items
- `net/pedroksl/advanced_ae/common/definitions/AAEItems`

### network
- `net/pedroksl/advanced_ae/network/AAENetworkHandler`
- `net/pedroksl/advanced_ae/network/packet/AAEConfigButtonPacket`
- `net/pedroksl/advanced_ae/network/packet/AdvPatternEncoderChangeDirectionPacket`
- `net/pedroksl/advanced_ae/network/packet/AdvPatternEncoderPacket`
- `net/pedroksl/advanced_ae/network/packet/ClearQuantumCrafterTerminalPacket`
- `net/pedroksl/advanced_ae/network/packet/ItemTrackingPacket`
- `net/pedroksl/advanced_ae/network/packet/KeysPressedPacket`
- `net/pedroksl/advanced_ae/network/packet/MenuSelectionPacket`
- `net/pedroksl/advanced_ae/network/packet/PatternConfigServerUpdatePacket`
- `net/pedroksl/advanced_ae/network/packet/PatternsUpdatePacket`
- `net/pedroksl/advanced_ae/network/packet/quantumarmor/QuantumArmorMagnetPacket`
- `net/pedroksl/advanced_ae/network/packet/quantumarmor/QuantumArmorStylePacket`
- `net/pedroksl/advanced_ae/network/packet/quantumarmor/QuantumArmorUpgradeFilterPacket`
- `net/pedroksl/advanced_ae/network/packet/quantumarmor/QuantumArmorUpgradeStatePacket`
- `net/pedroksl/advanced_ae/network/packet/quantumarmor/QuantumArmorUpgradeTogglePacket`
- `net/pedroksl/advanced_ae/network/packet/quantumarmor/QuantumArmorUpgradeValuePacket`
- `net/pedroksl/advanced_ae/network/packet/QuantumCrafterTerminalClientAction`
- `net/pedroksl/advanced_ae/network/packet/QuantumCrafterTerminalPacket`
- `net/pedroksl/advanced_ae/network/packet/SetStockAmountPacket`

## Nested JarJar Modules

- `META-INF/jarjar/ae2addonlib-1.0.3-1.21.1.jar` — `ae2addonlib` (92 classes, license: LGPL-3.0)
- `META-INF/jarjar/ae2wtlib_api-19.2.5.jar` — `ae2wtlib_api` (39 classes, license: MIT)

