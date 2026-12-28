# Dossier: FTB Ultimine (`ftbultimine`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ftb-ultimine-neoforge-2101.1.15.jar`
- **SHA-512:** `5938cf3f58b210769539de86e97769f84fe72d60eec6a6d13ecf9d26da5d24c9863c98b70ae688eea9433aef52d0226fd2c9b6f5196012a3a2cba0792e6e3985`
- **Size:** 177,109 bytes
- **Loader:** neoforge | **Version:** 2101.1.15
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** FTB Team
- **URL:** https://go.ftb.team/support-mod-issues
- **Dependencies:** architectury, ftbezcrystals, ftblibrary
- **Totals:** 96 classes, 0 blockstates, 1 item models, 89 en_us lang keys

## Description

Allows you to break multiple blocks at once

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/ftbultimine/`**: `tags`: 8

## Asset Inventory (`assets/`)

- **`assets/ftbultimine/`**: `lang`: 10, `models`: 1, `sidebar_buttons`: 1, `textures`: 1

## Top Java Packages

- `dev.ftb.mods.ftbultimine.shape` (12 classes)
- `dev.ftb.mods.ftbultimine` (10 classes)
- `dev.ftb.mods.ftbultimine.client` (7 classes)
- `dev.ftb.mods.ftbultimine.net` (6 classes)
- `dev.ftb.mods.ftbultimine.api.shape` (5 classes)
- `dev.ftb.mods.ftbultimine.rightclick` (5 classes)
- `dev.ftb.mods.ftbultimine.api.blockbreaking` (4 classes)
- `dev.ftb.mods.ftbultimine.api.blockselection` (4 classes)
- `dev.ftb.mods.ftbultimine.utils` (4 classes)
- `dev.ftb.mods.ftbultimine.api.crop` (3 classes)
- `dev.ftb.mods.ftbultimine.api.restriction` (3 classes)
- `dev.ftb.mods.ftbultimine.api.rightclick` (3 classes)
- `dev.ftb.mods.ftbultimine.api.util` (3 classes)
- `dev.ftb.mods.ftbultimine.config` (3 classes)
- `dev.ftb.mods.ftbultimine.api` (2 classes)
- `dev.ftb.mods.ftbultimine.client.neoforge` (2 classes)
- `dev.ftb.mods.ftbultimine.crops` (2 classes)
- `dev.ftb.mods.ftbultimine.integration.acceldecay` (2 classes)
- `dev.ftb.mods.ftbultimine.integration.agricraft` (2 classes)
- `dev.ftb.mods.ftbultimine.integration.ezcrystals.neoforge` (2 classes)

## Key Java Classes (Sample)

### commands
- `dev/ftb/mods/ftbultimine/FTBUltimineCommands`

### events
- `dev/ftb/mods/ftbultimine/RestrictionHandlerRegistry`
- `dev/ftb/mods/ftbultimine/api/blockbreaking/BlockBreakHandler`
- `dev/ftb/mods/ftbultimine/api/blockbreaking/RegisterBlockBreakHandlerEvent`
- `dev/ftb/mods/ftbultimine/api/blockselection/BlockSelectionHandler`
- `dev/ftb/mods/ftbultimine/api/blockselection/RegisterBlockSelectionHandlerEvent`
- `dev/ftb/mods/ftbultimine/api/crop/CropLikeHandler`
- `dev/ftb/mods/ftbultimine/api/crop/RegisterCropLikeEvent`
- `dev/ftb/mods/ftbultimine/api/restriction/RegisterRestrictionHandlerEvent`
- `dev/ftb/mods/ftbultimine/api/restriction/RestrictionHandler`
- `dev/ftb/mods/ftbultimine/api/rightclick/RegisterRightClickHandlerEvent`
- `dev/ftb/mods/ftbultimine/api/rightclick/RightClickHandler`
- `dev/ftb/mods/ftbultimine/api/shape/RegisterShapeEvent`
- `dev/ftb/mods/ftbultimine/crops/VanillaCropLikeHandler`
- `dev/ftb/mods/ftbultimine/event/LevelRenderLastEvent`
- `dev/ftb/mods/ftbultimine/integration/IntegrationHandler`
- `dev/ftb/mods/ftbultimine/integration/agricraft/AgriCraftCropLikeHandler`
- `dev/ftb/mods/ftbultimine/integration/ezcrystals/neoforge/EZCrystalsHandler`
- `dev/ftb/mods/ftbultimine/mixin/BlockMixin`

### config
- `dev/ftb/mods/ftbultimine/config/FTBUltimineClientConfig`
- `dev/ftb/mods/ftbultimine/config/FTBUltimineServerConfig`

### network
- `dev/ftb/mods/ftbultimine/net/KeyPressedPacket`
- `dev/ftb/mods/ftbultimine/net/ModeChangedPacket`
- `dev/ftb/mods/ftbultimine/net/SendShapePacket`
- `dev/ftb/mods/ftbultimine/net/SyncUltimineTimePacket`

