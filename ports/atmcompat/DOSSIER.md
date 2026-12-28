# Dossier: ATM: Compat (`atmcompat`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/atmcompat-1.21.1-1.0.0.jar`
- **SHA-512:** `2104dd1a595be0ed3abb70a58cb386d862e363016dd05fef3a5e0b88df6f07b2ad4eb054510b58edac52d44a691c82ea40c57707b0ce36d517938fe8f2281b4e`
- **Size:** 107,843 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.0.0
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** AllTheMods, LobsterJonn
- **URL:** -
- **Dependencies:** allthemodium, alltheores, ars_nouveau, enderio
- **Totals:** 30 classes, 1 blockstates, 7 item models, 10 en_us lang keys

## Description

Bridges AllTheModium and AllTheOres with other mods.
Brought to you by AllTheMods!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/allthemodium/`**: `recipe`: 10, `advancement`: 9, `enderio`: 3, `loot_table`: 1
- **`data/enderio/`**: `data_maps`: 1
- **`data/minecraft/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/allthemodium/`**: `models`: 19, `textures`: 14, `lang`: 7, `blockstates`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 9
- `ars_nouveau:enchanting_apparatus`: 1

## Top Java Packages

- `net.allthemods.atmcompat.datagen` (9 classes)
- `net.allthemods.atmcompat.compat.arsnouveau` (6 classes)
- `net.allthemods.atmcompat.compat.arsnouveau.datagen` (5 classes)
- `net.allthemods.atmcompat.compat.enderio.datagen` (4 classes)
- `net.allthemods.atmcompat.compat` (3 classes)
- `net.allthemods.atmcompat.compat.enderio` (2 classes)
- `net.allthemods.atmcompat` (1 classes)

## Key Java Classes (Sample)

### blocks
- `net/allthemods/atmcompat/compat/arsnouveau/ArsNouveauBlocks`

### items
- `net/allthemods/atmcompat/compat/enderio/EnderIOItems`

