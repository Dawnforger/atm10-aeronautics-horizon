# Dossier: Ars Creo (`ars_creo`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ars_creo-1.21.1-5.4.0.jar`
- **SHA-512:** `55204c30088bdfbb8764a50b0bf61aa80aeb234c5200aa5cc35224d1b58940df3e0fbbddc95df5277a60243f1bb8a3f565a0927e956ced1a2147605318a8631b`
- **Size:** 95,973 bytes
- **Loader:** neoforge | **Version:** ${file.jarVersion}
- **License:** LGPLv3 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Bailey
- **URL:** https://github.com/baileyholl/ars-creo/issues
- **Dependencies:** ars_nouveau, create
- **Totals:** 47 classes, 1 blockstates, 1 item models, 18 en_us lang keys

## Description

A create addon for Ars Nouveau

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/ars_creo/`**: `loot_table`: 1, `recipe`: 1
- **`data/create/`**: `tags`: 1
- **`data/minecraft/`**: `tags`: 2

## Asset Inventory (`assets/`)

- **`assets/ars_creo/`**: `lang`: 3, `models`: 2, `animations`: 1, `textures`: 1, `blockstates`: 1, `geo`: 1

## Recipe Types

- `minecraft:crafting_shapeless`: 1

## Top Java Packages

- `com.hollingsworth.ars_creo.contraption` (14 classes)
- `com.hollingsworth.ars_creo.client.render` (8 classes)
- `com.hollingsworth.ars_creo` (6 classes)
- `com.hollingsworth.ars_creo.contraption.source` (4 classes)
- `com.hollingsworth.ars_creo.network` (4 classes)
- `com.hollingsworth.ars_creo.mixin` (2 classes)
- `com.hollingsworth.ars_creo.common.display` (2 classes)
- `com.hollingsworth.ars_creo.common.registry` (2 classes)
- `com.hollingsworth.ars_creo.common.block` (2 classes)
- `com.hollingsworth.ars_creo.api` (1 classes)
- `com.hollingsworth.ars_creo.common` (1 classes)
- `com.hollingsworth.ars_creo.common.lib` (1 classes)

## Key Java Classes (Sample)

### events
- `com/hollingsworth/ars_creo/client/render/ClientHandler`
- `com/hollingsworth/ars_creo/mixin/SourceUtilMixin`
- `com/hollingsworth/ars_creo/mixin/GeoEntityRendererMixin`

### config
- `com/hollingsworth/ars_creo/CreoConfig`

### blocks
- `com/hollingsworth/ars_creo/common/block/StarbuncleWheelTile`
- `com/hollingsworth/ars_creo/common/block/StarbuncleWheelBlock`

### network
- `com/hollingsworth/ars_creo/network/ACNetworking`
- `com/hollingsworth/ars_creo/network/PacketUpdateContraption`
- `com/hollingsworth/ars_creo/network/PacketUpdateJarContraption`

