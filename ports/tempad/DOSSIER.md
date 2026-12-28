# Dossier: Tempad (`tempad`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/tempad-1.21.1-3.0.4-all.jar`
- **SHA-512:** `8f577c902ed0074f7636cda73f61f95a4bab4f4009c6039a3ccfaf5d70fe528ab8b9a88ba1f19548c70caea7f652d8b9fbdfba855b5543c3e660b64bd5b18bef`
- **Size:** 1,696,464 bytes
- **Loader:** neoforge | **Version:** 3.0.4
- **License:** ARR → **Policy:** `ARR_USE_JAR`
- **Authors:** CodexAdrian
- **URL:** https://modrinth.com/mod/tempad
- **Dependencies:** kotlinforforge, resourcefulconfig, resourcefullib
- **Totals:** 519 classes, 6 blockstates, 66 item models, 248 en_us lang keys

## Description

Create a portal to anywhere from anywhere!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 1
- **`data/curios/`**: `tags`: 3
- **`data/minecraft/`**: `tags`: 2
- **`data/neoforge/`**: `loot_modifiers`: 1
- **`data/tempad/`**: `recipe`: 29, `advancement`: 28, `loot_table`: 5, `tags`: 4, `advancements`: 2, `curios`: 2

## Asset Inventory (`assets/`)

- **`assets/minecraft/`**: `shaders`: 3
- **`assets/tempad/`**: `textures`: 164, `models`: 78, `blockstates`: 6, `sounds`: 6, `lang`: 2, `dynamiclights`: 1, `icon.png`: 1, `sounds.json`: 1
- **`assets/tempad_static/`**: `lang`: 4

## Recipe Types

- `minecraft:crafting_shaped`: 19
- `minecraft:crafting_shapeless`: 6
- `tempad:upgrade`: 3
- `create:mixing`: 1

## Top Java Packages

- `earth.terrarium.tempad.common.network.c2s` (51 classes)
- `earth.terrarium.tempad.common.config` (39 classes)
- `earth.terrarium.tempad.common.registries` (33 classes)
- `earth.terrarium.tempad.common.compat` (27 classes)
- `earth.terrarium.tempad.common.utils` (27 classes)
- `earth.terrarium.tempad.common.data` (25 classes)
- `earth.terrarium.tempad.common.network.s2c` (24 classes)
- `earth.terrarium.tempad.client.screen.tempad` (21 classes)
- `earth.terrarium.tempad.common.apps` (21 classes)
- `earth.terrarium.tempad.common.block` (21 classes)
- `earth.terrarium.tempad.common.items` (19 classes)
- `earth.terrarium.tempad.api.locations` (18 classes)
- `earth.terrarium.tempad.common.location_handlers` (17 classes)
- `earth.terrarium.tempad.api.sizing` (16 classes)
- `earth.terrarium.tempad.api.context` (14 classes)
- `earth.terrarium.tempad.common.menu` (13 classes)
- `earth.terrarium.tempad.api.tva_device.impl` (11 classes)
- `earth.terrarium.tempad.client` (11 classes)
- `earth.terrarium.tempad.client.screen` (11 classes)
- `earth.terrarium.tempad.common.block.timedoor_marker` (9 classes)

## Key Java Classes (Sample)

### events
- `earth/terrarium/tempad/api/event/TimedoorEvent`
- `earth/terrarium/tempad/api/locations/LocationHandler`
- `earth/terrarium/tempad/api/tva_device/ChrononHandler`
- `earth/terrarium/tempad/api/tva_device/ChrononHandlerKt`
- `earth/terrarium/tempad/api/tva_device/UpgradeHandler`
- `earth/terrarium/tempad/api/tva_device/UpgradeHandlerKt`
- `earth/terrarium/tempad/api/tva_device/impl/InfiniteChrononHandler`
- `earth/terrarium/tempad/api/tva_device/impl/ItemChrononHandler`
- `earth/terrarium/tempad/api/tva_device/impl/ItemUpgradeHandler`
- `earth/terrarium/tempad/api/tva_device/impl/MultiversalChrononHandler`
- `earth/terrarium/tempad/api/tva_device/impl/RudimentaryUpgradeHandler`
- `earth/terrarium/tempad/api/tva_device/impl/TempadChrononHandler`
- `earth/terrarium/tempad/api/tva_device/impl/WorkstationChrononHandler`
- `earth/terrarium/tempad/common/block/MetronomeItemHandler`
- `earth/terrarium/tempad/common/location_handlers/AnchorPointsData`
- `earth/terrarium/tempad/common/location_handlers/AnchorPointsHandler`
- `earth/terrarium/tempad/common/location_handlers/AnchorPointsHandlerKt`
- `earth/terrarium/tempad/common/location_handlers/DefaultLocationHandler`
- `earth/terrarium/tempad/common/location_handlers/PlayerHandler`
- `earth/terrarium/tempad/common/location_handlers/PlayerPointsData`
- `earth/terrarium/tempad/common/location_handlers/WalletLocationHandler`
- `earth/terrarium/tempad/common/mixin/PlayerModelAccessor`

### blocks
- `earth/terrarium/tempad/client/block/SpatialAnchorRenderer`
- `earth/terrarium/tempad/client/block/WorkstationRenderer`
- `earth/terrarium/tempad/client/block/WorkstationRendererKt`
- `earth/terrarium/tempad/common/block/MetronomeBe`
- `earth/terrarium/tempad/common/block/MetronomeBlock`
- `earth/terrarium/tempad/common/block/MetronomeDataContainer`
- `earth/terrarium/tempad/common/block/MetronomeItemHandler`
- `earth/terrarium/tempad/common/block/RudimentaryTempadBE`
- `earth/terrarium/tempad/common/block/RudimentaryTempadBlock`
- `earth/terrarium/tempad/common/block/WorkstationBE`
- `earth/terrarium/tempad/common/block/WorkstationBlock`
- `earth/terrarium/tempad/common/block/WorkstationChildBlock`
- `earth/terrarium/tempad/common/block/WorkstationChildBlockKt`
- `earth/terrarium/tempad/common/block/WorkstationTimedoorConfig`
- `earth/terrarium/tempad/common/block/timedoor_marker/AbstractMarkerBe`
- `earth/terrarium/tempad/common/block/timedoor_marker/AbstractMarkerBlock`
- `earth/terrarium/tempad/common/block/timedoor_marker/ChronomarkBE`
- `earth/terrarium/tempad/common/block/timedoor_marker/ChronomarkBlock`
- `earth/terrarium/tempad/common/block/timedoor_marker/TimedoorMarkerBE`
- `earth/terrarium/tempad/common/block/timedoor_marker/TimedoorMarkerBlock`
- `earth/terrarium/tempad/common/registries/ModBlocks`

### entities
- `earth/terrarium/tempad/client/entity/TimedoorRenderer`
- `earth/terrarium/tempad/client/entity/TimedoorRendererKt`
- `earth/terrarium/tempad/common/entity/TimedoorEntity`

### menus_screens
- `earth/terrarium/tempad/client/screen/ChronomarkScreen`
- `earth/terrarium/tempad/client/screen/MetronomeScreen`
- `earth/terrarium/tempad/client/screen/TickingScreen`
- `earth/terrarium/tempad/client/screen/TimeTwisterScreen`
- `earth/terrarium/tempad/client/screen/TimedoorMarkerScreen`
- `earth/terrarium/tempad/client/screen/WalletScreen`
- `earth/terrarium/tempad/client/screen/guide/KnowledgeScreen`
- `earth/terrarium/tempad/client/screen/tempad/AbstractTempadScreen`
- `earth/terrarium/tempad/client/screen/tempad/KnowledgeAppScreen`
- `earth/terrarium/tempad/client/screen/tempad/NewLocationScreen`
- `earth/terrarium/tempad/client/screen/tempad/PortalSetupScreen`
- `earth/terrarium/tempad/client/screen/tempad/SettingsScreen`
- `earth/terrarium/tempad/client/screen/tempad/Sorting`
- `earth/terrarium/tempad/client/screen/tempad/TeleportScreen`
- `earth/terrarium/tempad/client/screen/tempad/TimelineScreen`
- `earth/terrarium/tempad/common/menu/AbstractTempadMenu`
- `earth/terrarium/tempad/common/menu/CarriedMenuCtx`
- `earth/terrarium/tempad/common/menu/CarriedMenuCtxKt`
- `earth/terrarium/tempad/common/menu/MetronomeMenu`
- `earth/terrarium/tempad/common/menu/MetronomeMenuData`
- `earth/terrarium/tempad/common/menu/WalletMenu`

### config
- `earth/terrarium/tempad/common/block/WorkstationTimedoorConfig`
- `earth/terrarium/tempad/common/config/ClientConfig`
- `earth/terrarium/tempad/common/config/CommonConfig`
- `earth/terrarium/tempad/common/config/CommonConfigCache`
- `earth/terrarium/tempad/common/config/ConfigCache`
- `earth/terrarium/tempad/common/config/ConfigCacheKt`

### network
- `earth/terrarium/tempad/common/network/ClientPacketCompanion`
- `earth/terrarium/tempad/common/network/ServerPacketCompanion`
- `earth/terrarium/tempad/common/network/c2s/BackTrackLocation`
- `earth/terrarium/tempad/common/network/c2s/CreateLocationPacket`
- `earth/terrarium/tempad/common/network/c2s/DeleteLocationPacket`
- `earth/terrarium/tempad/common/network/c2s/OpenAppPacket`
- `earth/terrarium/tempad/common/network/c2s/OpenTempadPacket`
- `earth/terrarium/tempad/common/network/c2s/OpenTimedoorPacket`
- `earth/terrarium/tempad/common/network/c2s/RedirectAppPacket`
- `earth/terrarium/tempad/common/network/c2s/SaveSettingsPacket`
- `earth/terrarium/tempad/common/network/c2s/SetFavoritePacket`
- `earth/terrarium/tempad/common/network/c2s/SyncPortalSettingsPacket`
- `earth/terrarium/tempad/common/network/c2s/UpdateAnchorPacket`
- `earth/terrarium/tempad/common/network/c2s/UpdateChronomarkPacket`
- `earth/terrarium/tempad/common/network/c2s/UpdateMetronomePacket`
- `earth/terrarium/tempad/common/network/c2s/UpdateTempadLockPacket`
- `earth/terrarium/tempad/common/network/c2s/UseMacroPacket`
- `earth/terrarium/tempad/common/network/c2s/WriteToCardPacket`
- `earth/terrarium/tempad/common/network/s2c/OpenChronomark`
- `earth/terrarium/tempad/common/network/s2c/OpenTimeTwister`
- `earth/terrarium/tempad/common/network/s2c/OpenTimedoorMarker`
- `earth/terrarium/tempad/common/network/s2c/RotatePlayerMomentumPacket`

### recipes
- `earth/terrarium/tempad/common/recipe/TempadUpgradeRecipe`
- `earth/terrarium/tempad/common/recipe/UpgradeRecipeInput`

### items
- `earth/terrarium/tempad/common/registries/ModItems`

## Nested JarJar Modules

- `META-INF/jarjar/resourcefullibkt-neoforge-1.21-2.0.2.jar` — `resourcefullibkt` (14 classes, license: MIT)
- `META-INF/jarjar/common-storage-lib-data-neoforge-1.21.1-0.0.7.jar` — `common_storage_lib_data` (17 classes, license: MIT)
- `META-INF/jarjar/olympus-neoforge-1.21-1.0.18.jar` — `olympus` (89 classes, license: MIT)

