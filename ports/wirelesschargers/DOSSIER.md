# Dossier: Wireless Chargers (`wirelesschargers`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/wirelesschargers-1.0.9a-neoforge-mc1.21.jar`
- **SHA-512:** `00d14ed0e63c18ea5566cc691efe2a49f9eb024701251f212a78541b545926a72d3d6f85ef0c578117150a445f9b95944569094e899110daa8e5aac3d6dddffb`
- **Size:** 315,836 bytes
- **Loader:** neoforge | **Version:** 1.0.9+a
- **License:** All rights reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** SuperMartijn642
- **URL:** https://www.curseforge.com/minecraft/mc-mods/wireless-chargers
- **Dependencies:** supermartijn642configlib, supermartijn642corelib
- **Totals:** 27 classes, 4 blockstates, 4 item models, 23 en_us lang keys

## Description

Wireless Chargers adds chargers which can charge nearby blocks and players!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/minecraft/`**: `tags`: 2
- **`data/wirelesschargers/`**: `advancement`: 7, `loot_table`: 4, `recipe`: 4

## Asset Inventory (`assets/`)

- **`assets/minecraft/`**: `atlases`: 1
- **`assets/wirelesschargers/`**: `models`: 12, `textures`: 9, `blockstates`: 4, `lang`: 4

## Recipe Types

- `minecraft:crafting_shaped`: 4

## Top Java Packages

- `com.supermartijn642.wirelesschargers` (10 classes)
- `com.supermartijn642.wirelesschargers.generators` (7 classes)
- `com.supermartijn642.wirelesschargers.screen` (4 classes)
- `com.supermartijn642.wirelesschargers.compat.curios` (3 classes)
- `com.supermartijn642.wirelesschargers.packets` (2 classes)
- `com.supermartijn642.wirelesschargers.compat` (1 classes)

## Key Java Classes (Sample)

### block_entities
- `com/supermartijn642/wirelesschargers/ChargerBlockEntity`

### events
- `com/supermartijn642/wirelesschargers/compat/curios/CuriosHandler`
- `com/supermartijn642/wirelesschargers/compat/curios/DummyCuriosHandler`
- `com/supermartijn642/wirelesschargers/compat/curios/ICuriosHandler`

### network
- `com/supermartijn642/wirelesschargers/packets/CycleRedstoneModePacket`
- `com/supermartijn642/wirelesschargers/packets/ToggleHighlightAreaPacket`

### menus_screens
- `com/supermartijn642/wirelesschargers/screen/ChargerScreen`
- `com/supermartijn642/wirelesschargers/screen/EnergyBarWidget`
- `com/supermartijn642/wirelesschargers/screen/HighlightAreaButton`
- `com/supermartijn642/wirelesschargers/screen/RedstoneModeButton`

### config
- `com/supermartijn642/wirelesschargers/WirelessChargersConfig`

