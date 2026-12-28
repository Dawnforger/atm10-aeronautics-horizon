# Dossier: Energy Meter (`energymeter`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/energymeter-neoforge-1.21.1-0.5.3.jar`
- **SHA-512:** `1fc6c79a0ec35c3847aab7511b97f52c8bb4c1ba7171ae70162f1ef57ab0b412fc80f5bbeab90dd07b31ee27175bd084173952acb7153303bf11799cf0b955ca`
- **Size:** 398,419 bytes
- **Loader:** neoforge | **Version:** 1.21.1-0.5.3
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** Almost Reliable
- **URL:** https://github.com/AlmostReliable/energymeter/issues
- **Dependencies:** computercraft, guideme
- **Totals:** 130 classes, 2 blockstates, 2 item models, 64 en_us lang keys

## Description

Easily measure your energy rates.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/energymeter/`**: `advancement`: 2, `recipe`: 2, `loot_table`: 2
- **`data/minecraft/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/energymeter/`**: `textures`: 37, `models`: 21, `guides`: 7, `lang`: 4, `blockstates`: 2, `guideme_guides`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 2

## Top Java Packages

- `com.almostreliable.energymeter.block.component` (13 classes)
- `com.almostreliable.energymeter.util` (11 classes)
- `com.almostreliable.energymeter.data` (10 classes)
- `com.almostreliable.energymeter.client.screen.widget` (10 classes)
- `com.almostreliable.energymeter.network.action` (9 classes)
- `com.almostreliable.energymeter.block.entity` (8 classes)
- `com.almostreliable.energymeter.network.menu.handler` (7 classes)
- `com.almostreliable.energymeter.client.screen` (6 classes)
- `com.almostreliable.energymeter.client.screen.widget.base` (6 classes)
- `com.almostreliable.energymeter.core` (6 classes)
- `com.almostreliable.energymeter.block` (6 classes)
- `com.almostreliable.energymeter.block.multiblock` (5 classes)
- `com.almostreliable.energymeter` (4 classes)
- `com.almostreliable.energymeter.network.menu` (4 classes)
- `com.almostreliable.energymeter.network.packet` (4 classes)
- `com.almostreliable.energymeter.menu` (4 classes)
- `com.almostreliable.energymeter.compat.cct` (4 classes)
- `com.almostreliable.energymeter.compat` (4 classes)
- `com.almostreliable.energymeter.client` (3 classes)
- `com.almostreliable.energymeter.network` (2 classes)

## Key Java Classes (Sample)

### network
- `com/almostreliable/energymeter/network/action/EnumClientAction`
- `com/almostreliable/energymeter/network/action/IoSettingClientAction`
- `com/almostreliable/energymeter/network/action/TextValueClientAction`
- `com/almostreliable/energymeter/network/action/ClientAction`
- `com/almostreliable/energymeter/network/action/SimpleClientAction`
- `com/almostreliable/energymeter/network/action/ClientActionRegistry`
- `com/almostreliable/energymeter/network/action/package-info`
- `com/almostreliable/energymeter/network/menu/DataHandler`
- `com/almostreliable/energymeter/network/menu/MenuSynchronizer`
- `com/almostreliable/energymeter/network/menu/handler/BooleanDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/LongDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/DelegateDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/IntegerDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/FloatDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/package-info`
- `com/almostreliable/energymeter/network/menu/handler/EnumDataHandler`
- `com/almostreliable/energymeter/network/menu/AbstractDataHandler`
- `com/almostreliable/energymeter/network/menu/package-info`
- `com/almostreliable/energymeter/network/packet/ClientActionPacket`
- `com/almostreliable/energymeter/network/packet/MenuSyncPacket`
- `com/almostreliable/energymeter/network/packet/package-info`
- `com/almostreliable/energymeter/network/packet/EnergyRateUpdatePacket`
- `com/almostreliable/energymeter/network/PacketHandler`
- `com/almostreliable/energymeter/network/package-info`

### menus_screens
- `com/almostreliable/energymeter/network/menu/DataHandler`
- `com/almostreliable/energymeter/network/menu/MenuSynchronizer`
- `com/almostreliable/energymeter/network/menu/handler/BooleanDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/LongDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/DelegateDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/IntegerDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/FloatDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/package-info`
- `com/almostreliable/energymeter/network/menu/handler/EnumDataHandler`
- `com/almostreliable/energymeter/network/menu/AbstractDataHandler`
- `com/almostreliable/energymeter/network/menu/package-info`
- `com/almostreliable/energymeter/client/screen/MonitorScreen`
- `com/almostreliable/energymeter/client/screen/MeterTextBoxType`
- `com/almostreliable/energymeter/client/screen/SynchronizedContainerScreen`
- `com/almostreliable/energymeter/client/screen/widget/base/LayoutPositionedButton`
- `com/almostreliable/energymeter/client/screen/widget/base/ClickedOutsideListener`
- `com/almostreliable/energymeter/client/screen/widget/base/OutlinedCompositeWidget`
- `com/almostreliable/energymeter/client/screen/widget/base/LayoutPositionedWidget`
- `com/almostreliable/energymeter/client/screen/widget/base/package-info`
- `com/almostreliable/energymeter/client/screen/widget/RadioButton`
- `com/almostreliable/energymeter/client/screen/widget/DynamicMarqueeStringWidget`
- `com/almostreliable/energymeter/client/screen/widget/GuideButton`
- `com/almostreliable/energymeter/client/screen/widget/TabButton`
- `com/almostreliable/energymeter/client/screen/widget/IoConfigButton`
- `com/almostreliable/energymeter/client/screen/widget/NumberEditBox`

### events
- `com/almostreliable/energymeter/network/menu/DataHandler`
- `com/almostreliable/energymeter/network/menu/handler/BooleanDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/LongDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/DelegateDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/IntegerDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/FloatDataHandler`
- `com/almostreliable/energymeter/network/menu/handler/package-info`
- `com/almostreliable/energymeter/network/menu/handler/EnumDataHandler`
- `com/almostreliable/energymeter/network/menu/AbstractDataHandler`
- `com/almostreliable/energymeter/network/PacketHandler`
- `com/almostreliable/energymeter/mixin/WidgetTooltipMixin`
- `com/almostreliable/energymeter/mixin/package-info`
- `com/almostreliable/energymeter/block/component/GraphHandler`
- `com/almostreliable/energymeter/block/component/EnergyHandlerHost`
- `com/almostreliable/energymeter/block/component/EnergyHandler`

### config
- `com/almostreliable/energymeter/client/screen/widget/IoConfigButton`
- `com/almostreliable/energymeter/core/Config`
- `com/almostreliable/energymeter/block/component/IoConfig`

### blocks
- `com/almostreliable/energymeter/block/MonitorBlock`
- `com/almostreliable/energymeter/block/entity/TickableMenuBlock`
- `com/almostreliable/energymeter/block/entity/MeterBlockEntity`
- `com/almostreliable/energymeter/block/entity/MonitorBlockEntity`
- `com/almostreliable/energymeter/block/entity/TickableMenuBlockEntity`
- `com/almostreliable/energymeter/block/entity/package-info`
- `com/almostreliable/energymeter/block/MeterBlock`
- `com/almostreliable/energymeter/block/multiblock/MultiblockType`
- `com/almostreliable/energymeter/block/multiblock/MultiblockTypeProperty`
- `com/almostreliable/energymeter/block/multiblock/OptionalDirectionProperty`
- `com/almostreliable/energymeter/block/multiblock/package-info`
- `com/almostreliable/energymeter/block/multiblock/OptionalDirection`
- `com/almostreliable/energymeter/block/component/GraphHandler`
- `com/almostreliable/energymeter/block/component/IoConfig`
- `com/almostreliable/energymeter/block/component/EnergyHandlerHost`
- `com/almostreliable/energymeter/block/component/EnergyHandler`
- `com/almostreliable/energymeter/block/component/ForwardingEnergyStorage`
- `com/almostreliable/energymeter/block/component/package-info`
- `com/almostreliable/energymeter/block/FacingEntityBlock`
- `com/almostreliable/energymeter/block/package-info`

### entities
- `com/almostreliable/energymeter/block/entity/TickableMenuBlock`
- `com/almostreliable/energymeter/block/entity/MeterBlockEntity`
- `com/almostreliable/energymeter/block/entity/MonitorBlockEntity`
- `com/almostreliable/energymeter/block/entity/TickableMenuBlockEntity`
- `com/almostreliable/energymeter/block/entity/package-info`

### block_entities
- `com/almostreliable/energymeter/block/entity/MeterBlockEntity`
- `com/almostreliable/energymeter/block/entity/MonitorBlockEntity`
- `com/almostreliable/energymeter/block/entity/TickableMenuBlockEntity`

