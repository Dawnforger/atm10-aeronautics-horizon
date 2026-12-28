# Dossier: Explorer's Compass (`explorerscompass`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ExplorersCompass-1.21.1-3.4.0-neoforge.jar`
- **SHA-512:** `a1b2e385aaacb547763441fc23e9a33a0b1d67bd32094cd605ded3fbdd1c7a0e5fc4520fdfa090c29d2d3384b685e3ead91b32d20030e45632c94145ee3ec668`
- **Size:** 174,668 bytes
- **Loader:** neoforge | **Version:** 1.21.1-3.4.0-neoforge
- **License:** CC BY-NC-SA 4.0 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** ChaosTheDude
- **URL:** https://github.com/MattCzyr/ExplorersCompass
- **Dependencies:** none
- **Totals:** 36 classes, 0 blockstates, 32 item models, 68 en_us lang keys

## Description

Search for and locate structures anywhere in the world.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/explorerscompass/`**: `advancement`: 4, `recipe`: 2
- **`data/minecraft/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/explorerscompass/`**: `textures`: 32, `models`: 32, `lang`: 11

## Recipe Types

- `crafting_shapeless`: 1
- `crafting_shaped`: 1

## Top Java Packages

- `com.chaosthedude.explorerscompass.gui` (6 classes)
- `com.chaosthedude.explorerscompass.sorting` (6 classes)
- `com.chaosthedude.explorerscompass.util` (5 classes)
- `com.chaosthedude.explorerscompass.worker` (5 classes)
- `com.chaosthedude.explorerscompass.network` (4 classes)
- `com.chaosthedude.explorerscompass.client` (4 classes)
- `com.chaosthedude.explorerscompass.config` (3 classes)
- `com.chaosthedude.explorerscompass` (1 classes)
- `com.chaosthedude.explorerscompass.registry` (1 classes)
- `com.chaosthedude.explorerscompass.items` (1 classes)

## Key Java Classes (Sample)

### events
- `com/chaosthedude/explorerscompass/config/ConfigHandler`

### config
- `com/chaosthedude/explorerscompass/config/ConfigHandler`

### network
- `com/chaosthedude/explorerscompass/network/TeleportPacket`
- `com/chaosthedude/explorerscompass/network/SearchForNextPacket`
- `com/chaosthedude/explorerscompass/network/SyncPacket`
- `com/chaosthedude/explorerscompass/network/SearchPacket`

### menus_screens
- `com/chaosthedude/explorerscompass/gui/ExplorersCompassScreen`
- `com/chaosthedude/explorerscompass/gui/StructureSearchEntry`
- `com/chaosthedude/explorerscompass/gui/TransparentTextField`
- `com/chaosthedude/explorerscompass/gui/StructureSearchList`
- `com/chaosthedude/explorerscompass/gui/GuiWrapper`
- `com/chaosthedude/explorerscompass/gui/TransparentButton`

