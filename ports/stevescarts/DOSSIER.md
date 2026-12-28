# Dossier: StevesCarts2 (`stevescarts`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/stevescarts-1.21-1.2.18-neoforge.jar`
- **SHA-512:** `397503bc8ddac595296852cf3025a57df857ff4515f5795f99539ed2612cd5a837df9413941c935be5289f3d9ec3854ddaee013a2d014baa2968aa6156a18679`
- **Size:** 2,133,617 bytes
- **Loader:** neoforge | **Version:** 1.2.18
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** VSWE, CreeperHost
- **URL:** -
- **Dependencies:** polylib
- **Totals:** 517 classes, 32 blockstates, 202 item models, 709 en_us lang keys

## Description

I like trains.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/minecraft/`**: `tags`: 3, `advancement`: 1, `recipe`: 1
- **`data/stevescarts/`**: `recipe`: 195, `loot_table`: 30, `advancement`: 4

## Asset Inventory (`assets/`)

- **`assets/stevescarts/`**: `textures`: 420, `models`: 232, `blockstates`: 32, `sounds`: 16, `lang`: 2, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 190
- `minecraft:smelting`: 5
- `minecraft:smithing_transform`: 1

## Top Java Packages

- `vswe.stevescarts.helpers` (60 classes)
- `vswe.stevescarts.arcade.monopoly` (45 classes)
- `vswe.stevescarts.containers.slots` (39 classes)
- `vswe.stevescarts.modules.addons` (30 classes)
- `vswe.stevescarts.modules.realtimers` (24 classes)
- `vswe.stevescarts.arcade.tracks` (22 classes)
- `vswe.stevescarts.upgrades` (22 classes)
- `vswe.stevescarts.client.models` (21 classes)
- `vswe.stevescarts.network.packets` (18 classes)
- `vswe.stevescarts.modules.workers.tools` (14 classes)
- `vswe.stevescarts.blocks.tileentities` (12 classes)
- `vswe.stevescarts.client.guis` (12 classes)
- `vswe.stevescarts.modules.engines` (12 classes)
- `vswe.stevescarts.init` (11 classes)
- `vswe.stevescarts.blocks` (10 classes)
- `vswe.stevescarts.containers` (9 classes)
- `vswe.stevescarts.modules.workers` (9 classes)
- `vswe.stevescarts.datagen` (8 classes)
- `vswe.stevescarts.modules.storages.tanks` (8 classes)
- `vswe.stevescarts.api.modules.template` (7 classes)

## Key Java Classes (Sample)

### events
- `vswe/stevescarts/api/events/CartEvents`
- `vswe/stevescarts/arcade/tracks/TrackEnderHandler`
- `vswe/stevescarts/events/OverlayEventHandler`
- `vswe/stevescarts/helpers/storages/TransferHandler`
- `vswe/stevescarts/network/PacketHandler`

### block_entities
- `vswe/stevescarts/blocks/tileentities/TileEntityActivator`
- `vswe/stevescarts/blocks/tileentities/TileEntityBase`
- `vswe/stevescarts/blocks/tileentities/TileEntityCargo`
- `vswe/stevescarts/blocks/tileentities/TileEntityCartAssembler`
- `vswe/stevescarts/blocks/tileentities/TileEntityDistributor`
- `vswe/stevescarts/blocks/tileentities/TileEntityLiquid`
- `vswe/stevescarts/blocks/tileentities/TileEntityManager`
- `vswe/stevescarts/blocks/tileentities/TileEntityUpgrade`

### blocks
- `vswe/stevescarts/init/ModBlocks`

### items
- `vswe/stevescarts/init/ModItems`

### commands
- `vswe/stevescarts/modules/realtimers/ModuleCommand`

### network
- `vswe/stevescarts/network/PacketHandler`
- `vswe/stevescarts/network/packets/PacketActivator`
- `vswe/stevescarts/network/packets/PacketCargpManager`
- `vswe/stevescarts/network/packets/PacketCreateCart`
- `vswe/stevescarts/network/packets/PacketDistributorTile`
- `vswe/stevescarts/network/packets/PacketEntityData`
- `vswe/stevescarts/network/packets/PacketFluidSync`
- `vswe/stevescarts/network/packets/PacketGuiData`
- `vswe/stevescarts/network/packets/PacketMinecartButton`
- `vswe/stevescarts/network/packets/PacketMinecartTurn`

### config
- `vswe/stevescarts/SCConfig`

