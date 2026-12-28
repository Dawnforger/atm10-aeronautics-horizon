# Dossier: Journeymap (`journeymap`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/journeymap-neoforge-1.21.1-6.0.9.jar`
- **SHA-512:** `8900ee4cdb7d1ffb6559decdeec84ad479d04b2e7b01a60be9f6e328809af2bfd7a80077b7da0e49bc96261fe8fe274ba33c62f6c9f65302c783ed823c4ff746`
- **Size:** 4,320,499 bytes
- **Loader:** neoforge | **Version:** 1.21.1-6.0.9
- **License:** All rights reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** Techbrew, Mysticdrew
- **URL:** http://journeymap.info
- **Dependencies:** commonnetworking
- **Totals:** 931 classes, 0 blockstates, 0 item models, 1398 en_us lang keys

## Description

JourneyMap: Real-time map in-game or in a web browser as you explore. JourneyMap API: v2.0.0-1.21.1. Built: 2026-09-19-18:41:34.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Asset Inventory (`assets/`)

- **`assets/journeymap/`**: `theme`: 253, `textures`: 90, `ui`: 70, `lang`: 30, `shaders`: 13
- **`assets/minecraft/`**: `textures`: 218
- **`assets/quark/`**: `textures`: 105

## Top Java Packages

- `journeymap.client.texture` (53 classes)
- `journeymap.common.network.packets` (32 classes)
- `journeymap.client.ui.colorpalette` (27 classes)
- `journeymap.client.ui.option` (27 classes)
- `journeymap.api.client.impl` (26 classes)
- `journeymap.client.render.draw` (24 classes)
- `journeymap.client.ui.component.buttons` (24 classes)
- `journeymap.client.ui.theme` (24 classes)
- `journeymap.client.ui.waypointmanager` (24 classes)
- `journeymap.common.mixin.client` (24 classes)
- `journeymap.client.data` (20 classes)
- `journeymap.client.model.region` (20 classes)
- `journeymap.common.properties.config` (20 classes)
- `journeymap.client.ui.component` (19 classes)
- `journeymap.common.properties` (19 classes)
- `journeymap.common.waypoint` (19 classes)
- `journeymap.api.common` (17 classes)
- `journeymap.client.task.multi` (17 classes)
- `journeymap.client.io` (16 classes)
- `journeymap.client.waypoint` (16 classes)

## Key Java Classes (Sample)

### events
- `journeymap/api/client/impl/ClientEventManager`
- `journeymap/api/client/impl/DisplayUpdateEventThrottle`
- `journeymap/api/client/impl/ServerOverlayClientHandler`
- `journeymap/api/client/impl/event/EntityRegistrationEventImpl`
- `journeymap/api/services/EventBus`
- `journeymap/client/InternalStateHandler`
- `journeymap/client/event/NeoForgeChatEvents`
- `journeymap/client/event/NeoForgeChunkEvents`
- `journeymap/client/event/NeoForgeClientTickEvent`
- `journeymap/client/event/NeoForgeEventHandlerManager`
- `journeymap/client/event/NeoForgeHudOverlayEvents`
- `journeymap/client/event/NeoForgeKeyEvents`
- `journeymap/client/event/NeoForgeLoggedInEvent`
- `journeymap/client/event/NeoForgeRenderLevelStageEvent`
- `journeymap/client/event/NeoForgeScreenEvents`
- `journeymap/client/event/NeoForgeShaderRegistration`
- `journeymap/client/event/NeoForgeWorldEvent`
- `journeymap/client/event/dispatchers/CustomEventDispatcher`
- `journeymap/client/event/dispatchers/FullscreenEventDispatcher`
- `journeymap/client/event/handlers/ChatEventHandler`
- `journeymap/client/event/handlers/ChunkMonitorHandler`
- `journeymap/client/event/handlers/DeathPointHandler`
- `journeymap/client/event/handlers/EntityRadarUpdateEventHandler`
- `journeymap/client/event/handlers/HudOverlayHandler`
- `journeymap/client/event/handlers/KeybindingHandler`

### commands
- `journeymap/client/command/ClientCommandInvoker`
- `journeymap/client/command/CmdChatPosition`
- `journeymap/client/command/CmdEditWaypoint`
- `journeymap/client/command/CmdReloadWaypoint`
- `journeymap/client/command/CmdShareWaypoint`
- `journeymap/client/command/CmdTeleportWaypoint`
- `journeymap/client/command/JMCommand`
- `journeymap/client/command/JmPendingCommand`
- `journeymap/common/command/CreateWaypoint`

### blocks
- `journeymap/client/model/block/BiomeMD`
- `journeymap/client/model/block/BlockCoordIntPair`
- `journeymap/client/model/block/BlockDataArrays`
- `journeymap/client/model/block/BlockFlag`
- `journeymap/client/model/block/BlockMD`

### entities
- `journeymap/client/model/entity/AzureLibHelper`
- `journeymap/client/model/entity/EntityDTO`
- `journeymap/client/model/entity/EntityHelper`
- `journeymap/client/model/entity/GeckoLibHelper`

### config
- `journeymap/client/ui/component/IConfigFieldHolder`
- `journeymap/client/ui/component/buttons/CopyConfigButton`
- `journeymap/client/ui/component/popupscreenbutton/copyconfig/CopyConfigScreen`
- `journeymap/common/config/AdminAccessConfig`
- `journeymap/common/config/AdminConfig`
- `journeymap/common/config/NeoForgeConfig`
- `journeymap/common/properties/config/BooleanField`
- `journeymap/common/properties/config/ConfigField`
- `journeymap/common/properties/config/CustomField`
- `journeymap/common/properties/config/DoubleField`
- `journeymap/common/properties/config/EnumField`
- `journeymap/common/properties/config/FloatField`
- `journeymap/common/properties/config/GsonHelper`
- `journeymap/common/properties/config/IntegerField`
- `journeymap/common/properties/config/StringField`
- `journeymap/common/properties/config/custom/MinimapCaveLayerIntField`
- `journeymap/common/properties/config/custom/RenderDistanceIntField`
- `journeymap/common/properties/config/custom/ShowEntityNamesBooleanField`
- `journeymap/common/properties/config/custom/TopoMaxIntField`

### menus_screens
- `journeymap/client/ui/fullscreen/menu/FullScreenPopupMenu`

### network
- `journeymap/common/mixin/client/ClientCommonPacketListenerMixin`
- `journeymap/common/mixin/client/ClientPacketListenerMixin`
- `journeymap/common/mixin/client/NeoClientPacketListenerMixin`
- `journeymap/common/network/PacketBounds`
- `journeymap/common/network/PacketManager`
- `journeymap/common/network/dispatch/ClientNetworkDispatcher`
- `journeymap/common/network/dispatch/NetworkDispatcher`
- `journeymap/common/network/handler/ClientPacketHandler`
- `journeymap/common/network/handler/PacketHandler`
- `journeymap/common/network/handler/ServerWaypointHandler`
- `journeymap/common/network/model/ClientState`
- `journeymap/common/network/model/Location`
- `journeymap/common/network/model/PlayerLoc`
- `journeymap/common/network/model/PlayerLocation`
- `journeymap/common/network/model/ServerPropertyType`
- `journeymap/common/network/packets/ClientPermissionsPacket`
- `journeymap/common/network/packets/CommonPacket`
- `journeymap/common/network/packets/GlobalWaypointVisibilityPacket`
- `journeymap/common/network/packets/HandshakePacket`
- `journeymap/common/network/packets/MultiplayerOptionsPacket`
- `journeymap/common/network/packets/OverlayClearPacket`
- `journeymap/common/network/packets/OverlayRemovePacket`
- `journeymap/common/network/packets/OverlayShowPacket`
- `journeymap/common/network/packets/RemovePlayerPacket`
- `journeymap/common/network/packets/ServerAdminRequestPropPacket`

## Nested JarJar Modules

- `META-INF/jarjar/common-networking-neoforge-1.0.21-1.21.1.jar` — `commonnetworking` (16 classes, license: MIT)
- `META-INF/jarjar/journeymap-api-neoforge-2.0.0-1.21.1.jar` — `journeymap_api` (141 classes, license: All rights reserved)
- `META-INF/jarjar/pngj-2.1.0.jar` — `?` (115 classes, license: ?)

