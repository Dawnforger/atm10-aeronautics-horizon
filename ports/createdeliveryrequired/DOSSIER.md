# Dossier: Create Aeronautics: Delivery Required (`createdeliveryrequired`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/createdeliveryrequired-1.0.2.jar`
- **SHA-512:** `2a19b78b3f6f12d3e7f60892eefaf853af75e51b68e08f6d3d3067e46ef46e252a975f0e37e55e1834727e17ba1da0f515b397561cbfef8a4c6cfa57bd0c4963`
- **Size:** 467,452 bytes
- **Loader:** neoforge | **Version:** 1.0.2
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** ildimas
- **URL:** -
- **Dependencies:** aeronautics, create, create_vibrant_vaults, createdeco, ldlib2, numismatics, ponderjs, sable, tfmg
- **Totals:** 124 classes, 5 blockstates, 7 item models, 363 en_us lang keys

## Description

Adds delivery contracts for Create Aeronautics vehicles and Sable sub-levels.
Players can pick timed jobs from Contractor blocks, scan delivered inventories, and earn currency rewards.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/createdeliveryrequired/`**: `recipe`: 6, `loot_table`: 5

## Asset Inventory (`assets/`)

- **`assets/createdeliveryrequired/`**: `textures`: 27, `models`: 12, `blockstates`: 5, `kubejs`: 3, `lang`: 3, `particles`: 1, `ui`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 6

## Top Java Packages

- `io.github.ildimas.createdelivery.delivery` (24 classes)
- `io.github.ildimas.createdelivery.network` (22 classes)
- `io.github.ildimas.createdelivery.menu` (18 classes)
- `io.github.ildimas.createdelivery.contract` (13 classes)
- `io.github.ildimas.createdelivery.client.gui` (8 classes)
- `io.github.ildimas.createdelivery.block.entity` (7 classes)
- `io.github.ildimas.createdelivery.registry` (7 classes)
- `io.github.ildimas.createdelivery.client` (6 classes)
- `io.github.ildimas.createdelivery` (5 classes)
- `io.github.ildimas.createdelivery.block` (5 classes)
- `io.github.ildimas.createdelivery.client.particle` (2 classes)
- `io.github.ildimas.createdelivery.integration` (2 classes)
- `io.github.ildimas.createdelivery.item` (2 classes)
- `io.github.ildimas.createdelivery.util` (2 classes)
- `io.github.ildimas.createdelivery.mixin.client` (1 classes)

## Key Java Classes (Sample)

### config
- `io/github/ildimas/createdelivery/Config`

### blocks
- `io/github/ildimas/createdelivery/block/AdminBlock`
- `io/github/ildimas/createdelivery/block/ContractorBlock`
- `io/github/ildimas/createdelivery/block/MarketBlock`
- `io/github/ildimas/createdelivery/block/P2PLinkBlock`
- `io/github/ildimas/createdelivery/block/P2PTerminalBlock`
- `io/github/ildimas/createdelivery/block/entity/ContractorBlockEntity`
- `io/github/ildimas/createdelivery/block/entity/P2PLinkBlockEntity`
- `io/github/ildimas/createdelivery/registry/ModBlocks`

### block_entities
- `io/github/ildimas/createdelivery/block/entity/ContractorBlockEntity`
- `io/github/ildimas/createdelivery/block/entity/P2PLinkBlockEntity`

### entities
- `io/github/ildimas/createdelivery/block/entity/ContractorBlockEntity`
- `io/github/ildimas/createdelivery/block/entity/P2PLinkBlockEntity`

### menus_screens
- `io/github/ildimas/createdelivery/client/gui/AdminScreen`
- `io/github/ildimas/createdelivery/client/gui/ContractorScreen`
- `io/github/ildimas/createdelivery/client/gui/P2PLinkScreen`
- `io/github/ildimas/createdelivery/menu/AdminMenu`
- `io/github/ildimas/createdelivery/menu/ContractorMenu`
- `io/github/ildimas/createdelivery/menu/ContractorMenuLayout`
- `io/github/ildimas/createdelivery/menu/P2PLinkMenu`

### commands
- `io/github/ildimas/createdelivery/delivery/DeliveryZoneCommands`

### items
- `io/github/ildimas/createdelivery/item/DeliveryMarkerItem`
- `io/github/ildimas/createdelivery/item/NumismaticsMonocleItem`
- `io/github/ildimas/createdelivery/registry/ModItems`

### events
- `io/github/ildimas/createdelivery/mixin/client/GoggleOverlayRendererMixin`

### network
- `io/github/ildimas/createdelivery/network/ClientboundAdminPriceListPayload`
- `io/github/ildimas/createdelivery/network/ClientboundContractWaypointPayload`
- `io/github/ildimas/createdelivery/network/ClientboundContractorStatePayload`
- `io/github/ildimas/createdelivery/network/ClientboundFlarePayload`
- `io/github/ildimas/createdelivery/network/ModNetworking`
- `io/github/ildimas/createdelivery/network/ServerboundAdminEditPricePayload`
- `io/github/ildimas/createdelivery/network/ServerboundContractorActionPayload`
- `io/github/ildimas/createdelivery/network/ServerboundP2PLinkRenamePayload`

