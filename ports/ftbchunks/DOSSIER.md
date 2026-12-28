# Dossier: FTB Chunks (`ftbchunks`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ftb-chunks-neoforge-2101.1.22.jar`
- **SHA-512:** `6589c6f9efb86b0f50963143a9c3c5647aeded698825189494455013441bae7973c1b83f95fce35d3f0b5239a8afd153c8b55ce4a3a6b21fd5d44ae47cecb2d8`
- **Size:** 655,807 bytes
- **Loader:** neoforge | **Version:** 2101.1.22
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** FTB Team
- **URL:** https://go.ftb.team/support-mod-issues
- **Dependencies:** architectury, ftbbackups3, ftblibrary, ftbteams
- **Totals:** 238 classes, 0 blockstates, 0 item models, 344 en_us lang keys

## Description

Claim chunks to protect your base from griefers!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/ftbchunks/`**: `tags`: 6

## Asset Inventory (`assets/`)

- **`assets/abundance/`**: `ftbchunks_block_colors.json`: 1
- **`assets/ae2/`**: `ftbchunks_block_colors.json`: 1
- **`assets/ars_elemental/`**: `ftbchunks_block_colors.json`: 1
- **`assets/ars_nouveau/`**: `ftbchunks_block_colors.json`: 1
- **`assets/autumnity/`**: `ftbchunks_block_colors.json`: 1
- **`assets/betterendforge/`**: `ftbchunks_block_colors.json`: 1
- **`assets/biomesoplenty/`**: `ftbchunks_block_colors.json`: 1
- **`assets/byg/`**: `ftbchunks_block_colors.json`: 1
- **`assets/create/`**: `ftbchunks_block_colors.json`: 1
- **`assets/environmental/`**: `ftbchunks_block_colors.json`: 1
- **`assets/ftbchunks/`**: `textures`: 31, `lang`: 9, `sidebar_buttons`: 2
- **`assets/integrateddynamics/`**: `ftbchunks_block_colors.json`: 1
- **`assets/minecraft/`**: `ftbchunks_block_colors.json`: 1
- **`assets/mininggadgets/`**: `ftbchunks_block_colors.json`: 1
- **`assets/myrtrees/`**: `ftbchunks_block_colors.json`: 1
- **`assets/pneumaticcraft/`**: `ftbchunks_block_colors.json`: 1
- **`assets/projectred-exploration/`**: `ftbchunks_block_colors.json`: 1
- **`assets/projectvibrantjourneys/`**: `ftbchunks_block_colors.json`: 1
- **`assets/psi/`**: `ftbchunks_block_colors.json`: 1
- **`assets/traverse/`**: `ftbchunks_block_colors.json`: 1

## Top Java Packages

- `dev.ftb.mods.ftbchunks.client.gui` (54 classes)
- `dev.ftb.mods.ftbchunks.client.map` (28 classes)
- `dev.ftb.mods.ftbchunks.net` (28 classes)
- `dev.ftb.mods.ftbchunks.api` (16 classes)
- `dev.ftb.mods.ftbchunks` (15 classes)
- `dev.ftb.mods.ftbchunks.data` (13 classes)
- `dev.ftb.mods.ftbchunks.core.mixin` (12 classes)
- `dev.ftb.mods.ftbchunks.client` (10 classes)
- `dev.ftb.mods.ftbchunks.client.minimap.components` (10 classes)
- `dev.ftb.mods.ftbchunks.client.mapicon` (8 classes)
- `dev.ftb.mods.ftbchunks.util` (8 classes)
- `dev.ftb.mods.ftbchunks.api.event` (5 classes)
- `dev.ftb.mods.ftbchunks.client.map.color` (5 classes)
- `dev.ftb.mods.ftbchunks.api.client.icon` (4 classes)
- `dev.ftb.mods.ftbchunks.neoforge` (4 classes)
- `dev.ftb.mods.ftbchunks.api.client.event` (3 classes)
- `dev.ftb.mods.ftbchunks.api.client.minimap` (3 classes)
- `dev.ftb.mods.ftbchunks.api.client.waypoint` (2 classes)
- `dev.ftb.mods.ftbchunks.client.minimap` (2 classes)
- `dev.ftb.mods.ftbchunks.client.neoforge` (2 classes)

## Key Java Classes (Sample)

### config
- `dev/ftb/mods/ftbchunks/FTBChunksWorldConfig`
- `dev/ftb/mods/ftbchunks/client/FTBChunksClientConfig`
- `dev/ftb/mods/ftbchunks/client/minimap/MinimapComponentConfig`

### commands
- `dev/ftb/mods/ftbchunks/FTBChunksCommands`

### blocks

### items

### events
- `dev/ftb/mods/ftbchunks/api/client/event/ChunksUpdatedFromServerEvent`
- `dev/ftb/mods/ftbchunks/api/client/event/MapIconEvent`
- `dev/ftb/mods/ftbchunks/api/client/event/WaypointManagerEvent`
- `dev/ftb/mods/ftbchunks/api/event/ClaimedChunkEvent`
- `dev/ftb/mods/ftbchunks/api/event/CustomMinYEvent`
- `dev/ftb/mods/ftbchunks/client/map/PendingUpdateEvents`
- `dev/ftb/mods/ftbchunks/core/mixin/ArmorStandMixin`
- `dev/ftb/mods/ftbchunks/core/mixin/BiomeMixin`
- `dev/ftb/mods/ftbchunks/core/mixin/BlockStateMixin`
- `dev/ftb/mods/ftbchunks/core/mixin/ChunkMapMixin`
- `dev/ftb/mods/ftbchunks/core/mixin/ClientPacketListenerMixin`
- `dev/ftb/mods/ftbchunks/core/mixin/FireBlockMixin`
- `dev/ftb/mods/ftbchunks/core/mixin/FlowingFluidMixin`
- `dev/ftb/mods/ftbchunks/core/mixin/GuiMixin`
- `dev/ftb/mods/ftbchunks/core/mixin/ItemFrameMixin`
- `dev/ftb/mods/ftbchunks/core/mixin/PistonBaseBlockMixin`
- `dev/ftb/mods/ftbchunks/core/mixin/UtilMixin`
- `dev/ftb/mods/ftbchunks/core/mixin/VehicleEntityMixin`

### menus_screens
- `dev/ftb/mods/ftbchunks/client/gui/AddWaypointOverlay`
- `dev/ftb/mods/ftbchunks/client/gui/ChunkScreen`
- `dev/ftb/mods/ftbchunks/client/gui/ChunkScreenPanel`
- `dev/ftb/mods/ftbchunks/client/gui/EntityIconSettingsScreen`
- `dev/ftb/mods/ftbchunks/client/gui/GuiClaimMode`
- `dev/ftb/mods/ftbchunks/client/gui/LargeMapScreen`
- `dev/ftb/mods/ftbchunks/client/gui/MapIconWidget`
- `dev/ftb/mods/ftbchunks/client/gui/MapScreenButtonPanel`
- `dev/ftb/mods/ftbchunks/client/gui/MapTileWidget`
- `dev/ftb/mods/ftbchunks/client/gui/MinimapInfoSortScreen`
- `dev/ftb/mods/ftbchunks/client/gui/PointerIcon`
- `dev/ftb/mods/ftbchunks/client/gui/RegionMapPanel`
- `dev/ftb/mods/ftbchunks/client/gui/SliceCreationGUI`
- `dev/ftb/mods/ftbchunks/client/gui/WaypointAddScreen`
- `dev/ftb/mods/ftbchunks/client/gui/WaypointEditorScreen`
- `dev/ftb/mods/ftbchunks/client/gui/WaypointShareMenu`

### network
- `dev/ftb/mods/ftbchunks/core/mixin/ClientPacketListenerMixin`
- `dev/ftb/mods/ftbchunks/net/AddWaypointPacket`
- `dev/ftb/mods/ftbchunks/net/ChunkChangeResponsePacket`
- `dev/ftb/mods/ftbchunks/net/LoadedChunkViewPacket`
- `dev/ftb/mods/ftbchunks/net/LoginDataPacket`
- `dev/ftb/mods/ftbchunks/net/OpenClaimGUIPacket`
- `dev/ftb/mods/ftbchunks/net/PartialPackets`
- `dev/ftb/mods/ftbchunks/net/PlayerDeathPacket`
- `dev/ftb/mods/ftbchunks/net/PlayerVisibilityPacket`
- `dev/ftb/mods/ftbchunks/net/RequestBlockColorPacket`
- `dev/ftb/mods/ftbchunks/net/RequestChunkChangePacket`
- `dev/ftb/mods/ftbchunks/net/RequestMapDataPacket`
- `dev/ftb/mods/ftbchunks/net/SendChunkPacket`
- `dev/ftb/mods/ftbchunks/net/SendGeneralDataPacket`
- `dev/ftb/mods/ftbchunks/net/SendManyChunksPacket`
- `dev/ftb/mods/ftbchunks/net/SendPlayerPositionPacket`
- `dev/ftb/mods/ftbchunks/net/ShareWaypointPacket`
- `dev/ftb/mods/ftbchunks/net/SyncRXPacket`
- `dev/ftb/mods/ftbchunks/net/SyncTXPacket`
- `dev/ftb/mods/ftbchunks/net/TeleportFromMapPacket`
- `dev/ftb/mods/ftbchunks/net/UpdateForceLoadExpiryPacket`

