# Dossier: Akashic Tome (`akashictome`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/AkashicTome-1.8-30.jar`
- **SHA-512:** `c0061c263e1d701e71a75355c3db11c9a975dd1e47da0fe6592973bf12d4f5b44aa476f5daaeec42a3146a8d94fe96f1d57f1a4e37dcd18357e4d752b1a194bb`
- **Size:** 50,256 bytes
- **Loader:** neoforge | **Version:** ${file.jarVersion}
- **License:** Creative Commons Attribution-NonCommercial-ShareAlike 3.0 Unported License → **Policy:** `ARR_USE_JAR`
- **Authors:** Vazkii, MoreThanHidden, Uraneptus
- **URL:** https://github.com/Vazkii/AkashicTome
- **Dependencies:** none
- **Totals:** 17 classes, 0 blockstates, 1 item models, 11 en_us lang keys

## Description

The book to end all books.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/akashictome/`**: `recipe`: 2

## Asset Inventory (`assets/`)

- **`assets/akashictome/`**: `lang`: 10, `textures`: 2, `models`: 1

## Recipe Types

- `akashictome:attachment`: 1
- `minecraft:crafting_shapeless`: 1

## Top Java Packages

- `vazkii.akashictome` (7 classes)
- `vazkii.akashictome.network` (3 classes)
- `vazkii.akashictome.client` (3 classes)
- `vazkii.akashictome.proxy` (2 classes)
- `vazkii.akashictome.data_components` (2 classes)

## Key Java Classes (Sample)

### events
- `vazkii/akashictome/MorphingHandler`
- `vazkii/akashictome/ConfigHandler`
- `vazkii/akashictome/network/NetworkHandler`
- `vazkii/akashictome/client/HUDHandler`

### config
- `vazkii/akashictome/ConfigHandler`

### network
- `vazkii/akashictome/network/MessageMorphTome`
- `vazkii/akashictome/network/MessageUnmorphTome`
- `vazkii/akashictome/network/NetworkHandler`

