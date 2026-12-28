# Dossier: Create Stock Bridge (`createstockbridge`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/createstockbridge-1.21.1-0.2.0.jar`
- **SHA-512:** `5c5bc8c077a2eb80fb7625f982c7ce77c79fd0db14b02f880fe66946863af7cf493d502497a74d9d9507d2402fb98f701b0a43cf29989850f3ca24274d4e3c36`
- **Size:** 180,413 bytes
- **Loader:** neoforge | **Version:** 0.2.0
- **License:** MIT License → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** tom5454
- **URL:** https://www.curseforge.com/minecraft/mc-mods/create-stock-bridge
- **Dependencies:** ae2, create
- **Totals:** 44 classes, 1 blockstates, 2 item models, 13 en_us lang keys

## Description

Links the Create Stock network with Applied Energistics

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/createstockbridge/`**: `advancement`: 1, `loot_table`: 1, `recipe`: 1
- **`data/minecraft/`**: `tags`: 2

## Asset Inventory (`assets/`)

- **`assets/ae2/`**: `screens`: 1, `textures`: 1
- **`assets/createstockbridge/`**: `models`: 5, `lang`: 4, `blockstates`: 1, `ponder`: 1, `textures`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 1

## Top Java Packages

- `com.tom.stockbridge.ae` (15 classes)
- `com.tom.stockbridge.ae.util` (6 classes)
- `com.tom.stockbridge.ae.menu` (5 classes)
- `com.tom.stockbridge` (4 classes)
- `com.tom.stockbridge.block.entity` (3 classes)
- `com.tom.stockbridge.data` (3 classes)
- `com.tom.stockbridge.util` (3 classes)
- `com.tom.stockbridge.client` (2 classes)
- `com.tom.stockbridge.network` (2 classes)
- `com.tom.stockbridge.mixin` (1 classes)

## Key Java Classes (Sample)

### block_entities
- `com/tom/stockbridge/ae/AbstractAEStockBridgeBlockEntity`
- `com/tom/stockbridge/ae/AEStockBridgeBlockEntity`
- `com/tom/stockbridge/block/entity/AbstractStockBridgeBlockEntity`
- `com/tom/stockbridge/mixin/PackagerBlockEntityMixin`

### menus_screens
- `com/tom/stockbridge/ae/menu/AEStockBridgeMenu`
- `com/tom/stockbridge/ae/menu/AEStockBridgeScreen`
- `com/tom/stockbridge/ae/menu/Context`
- `com/tom/stockbridge/ae/menu/RemoteItemStrategy`

### blocks
- `com/tom/stockbridge/block/entity/AbstractStockBridgeBlockEntity`
- `com/tom/stockbridge/block/entity/BridgeBehaviour`

### entities
- `com/tom/stockbridge/block/entity/AbstractStockBridgeBlockEntity`
- `com/tom/stockbridge/block/entity/BridgeBehaviour`

### events
- `com/tom/stockbridge/mixin/PackagerBlockEntityMixin`
- `com/tom/stockbridge/network/NetworkHandler`

### network
- `com/tom/stockbridge/network/DataPacket`
- `com/tom/stockbridge/network/NetworkHandler`

