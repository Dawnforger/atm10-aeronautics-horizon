# Dossier: Nature's Compass (`naturescompass`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/NaturesCompass-1.21.1-3.4.0-neoforge.jar`
- **SHA-512:** `5314b536bcb9a594a9cf2bbd46c82468d17e1559bd6c00da9d91e96c0814f50416799a011705f0d184bd731dac3f03dec009c76fea3d02b3556a6013f9649014`
- **Size:** 224,657 bytes
- **Loader:** neoforge | **Version:** 1.21.1-3.4.0-neoforge
- **License:** CC BY-NC-SA 4.0 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** ChaosTheDude
- **URL:** https://github.com/MattCzyr/NaturesCompass
- **Dependencies:** none
- **Totals:** 33 classes, 0 blockstates, 32 item models, 44 en_us lang keys

## Description

Search for a biome and get information about it.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/minecraft/`**: `tags`: 1
- **`data/naturescompass/`**: `advancement`: 4, `recipe`: 2

## Asset Inventory (`assets/`)

- **`assets/naturescompass/`**: `textures`: 32, `models`: 32, `lang`: 21

## Recipe Types

- `crafting_shaped`: 1
- `crafting_shapeless`: 1

## Top Java Packages

- `com.chaosthedude.naturescompass.sorting` (7 classes)
- `com.chaosthedude.naturescompass.util` (6 classes)
- `com.chaosthedude.naturescompass.gui` (6 classes)
- `com.chaosthedude.naturescompass.network` (4 classes)
- `com.chaosthedude.naturescompass.client` (4 classes)
- `com.chaosthedude.naturescompass.config` (3 classes)
- `com.chaosthedude.naturescompass` (1 classes)
- `com.chaosthedude.naturescompass.registry` (1 classes)
- `com.chaosthedude.naturescompass.items` (1 classes)

## Key Java Classes (Sample)

### events
- `com/chaosthedude/naturescompass/config/ConfigHandler`

### config
- `com/chaosthedude/naturescompass/config/ConfigHandler`

### network
- `com/chaosthedude/naturescompass/network/TeleportPacket`
- `com/chaosthedude/naturescompass/network/SearchForNextPacket`
- `com/chaosthedude/naturescompass/network/SyncPacket`
- `com/chaosthedude/naturescompass/network/SearchPacket`

### menus_screens
- `com/chaosthedude/naturescompass/gui/TransparentTextField`
- `com/chaosthedude/naturescompass/gui/BiomeSearchEntry`
- `com/chaosthedude/naturescompass/gui/GuiWrapper`
- `com/chaosthedude/naturescompass/gui/NaturesCompassScreen`
- `com/chaosthedude/naturescompass/gui/TransparentButton`
- `com/chaosthedude/naturescompass/gui/BiomeSearchList`

