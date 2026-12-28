# Dossier: Crafting On A Stick (`crafting_on_a_stick`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/crafting_on_a_stick-1.21.0.6.jar`
- **SHA-512:** `cc8c9ab6a3f8ba41787771bbdf3c7610fec7ae4640febb11c5a9b139abbde4e230e19df34543f324e81cb33b4329efac1e7c40dbf467fbd1b51444fb8d681d86`
- **Size:** 78,732 bytes
- **Loader:** neoforge | **Version:** 1.21.0.6
- **License:** GNU GENERAL PUBLIC LICENSE → **Policy:** `ARR_USE_JAR`
- **Authors:** OfekN
- **URL:** https://www.curseforge.com/minecraft/mc-mods/crafting-on-a-stick
- **Dependencies:** none
- **Totals:** 42 classes, 0 blockstates, 9 item models, 14 en_us lang keys

## Description

This mod adds multiple workbenches on a stick:
 - Crafting Table
 - Anvil
 - Loom
 - Grindstone
 - Grindstone
 - Cartography Table
 - Cartography Table
 - Stonecutter
 - Smithing Table

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/crafting_on_a_stick/`**: `recipe`: 18, `curios`: 2
- **`data/curios/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/crafting_on_a_stick/`**: `lang`: 19, `textures`: 10, `models`: 9

## Recipe Types

- `minecraft:crafting_shaped`: 9
- `minecraft:crafting_shapeless`: 9

## Top Java Packages

- `com.ofekn.crafting_on_a_stick` (18 classes)
- `com.ofekn.crafting_on_a_stick.client` (11 classes)
- `com.ofekn.crafting_on_a_stick.api` (5 classes)
- `com.ofekn.crafting_on_a_stick.integration` (4 classes)
- `com.ofekn.crafting_on_a_stick.network` (4 classes)

## Key Java Classes (Sample)

### config
- `com/ofekn/crafting_on_a_stick/COASConfig`

### items
- `com/ofekn/crafting_on_a_stick/ModItems`

### events
- `com/ofekn/crafting_on_a_stick/client/ClientModEvents`
- `com/ofekn/crafting_on_a_stick/network/COASPacketHandler`

### network
- `com/ofekn/crafting_on_a_stick/network/COASPacketHandler`
- `com/ofekn/crafting_on_a_stick/network/SBOpen`
- `com/ofekn/crafting_on_a_stick/network/package-info`

