# Dossier: Chipped (`chipped`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/chipped-neoforge-1.21.1-4.0.2.jar`
- **SHA-512:** `f3083b01267e7c674c4b42f45a317c93ee7723443cba2051fe5bc593638b533b0fe90699e2101661c934dff458eab693cce4e188533bfe977778c249563a2fa5`
- **Size:** 15,020,578 bytes
- **Loader:** neoforge | **Version:** 4.0.2
- **License:** Terrarium License → **Policy:** `ARR_USE_JAR`
- **Authors:** Alex Nijjar, Grimbop, Kekie6, ThatGravyBoat
- **URL:** https://www.curseforge.com/minecraft/mc-mods/chipped
- **Dependencies:** athena, jei, resourcefullib
- **Totals:** 62 classes, 6981 blockstates, 6993 item models, 7265 en_us lang keys

## Description

Every block needs a friend!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/chipped/`**: `tags`: 554, `advancement`: 13, `recipe`: 13, `loot_table`: 7, `recipes`: 1
- **`data/minecraft/`**: `tags`: 44, `advancement`: 7, `recipe`: 7

## Asset Inventory (`assets/`)

- **`assets/chipped/`**: `models`: 16832, `textures`: 12341, `blockstates`: 6981, `resourcefullib`: 14, `lang`: 1

## Recipe Types

- `chipped:workbench`: 8
- `minecraft:crafting_shaped`: 7
- `minecraft:crafting_shapeless`: 6

## Top Java Packages

- `earth.terrarium.chipped.common.registry` (23 classes)
- `earth.terrarium.chipped.client.screens` (5 classes)
- `earth.terrarium.chipped.common.blocks` (5 classes)
- `earth.terrarium.chipped.common.palette` (5 classes)
- `earth.terrarium.chipped.common.compat.rei` (3 classes)
- `earth.terrarium.chipped.common.menus` (3 classes)
- `earth.terrarium.chipped.common.network` (3 classes)
- `earth.terrarium.chipped.client.neoforge` (2 classes)
- `earth.terrarium.chipped.common.compat.jei` (2 classes)
- `earth.terrarium.chipped.mixins` (2 classes)
- `architectury_inject_chipped_common_bd769ba2d9f947ddbad4c273a62992ef_98f90195ca44b56a6bef1a3273c0c29de44d7652965bf0978ad339e4d3b712ebchippedcommon1211402devjar` (1 classes)
- `earth.terrarium.chipped` (1 classes)
- `earth.terrarium.chipped.client` (1 classes)
- `earth.terrarium.chipped.client.compat.rei.neoforge` (1 classes)
- `earth.terrarium.chipped.client.screens.neoforge` (1 classes)
- `earth.terrarium.chipped.common.items` (1 classes)
- `earth.terrarium.chipped.common.recipes` (1 classes)
- `earth.terrarium.chipped.common.registry.base` (1 classes)
- `earth.terrarium.chipped.neoforge` (1 classes)

## Key Java Classes (Sample)

### network
- `earth/terrarium/chipped/common/network/NetworkHandler`
- `earth/terrarium/chipped/common/network/ServerboundCraftPacket`

### events
- `earth/terrarium/chipped/common/network/NetworkHandler`
- `earth/terrarium/chipped/mixins/BlockBehaviourMixin`
- `earth/terrarium/chipped/mixins/NetherWartBlockMixin`

### blocks
- `earth/terrarium/chipped/common/registry/ModBlocks`

### items
- `earth/terrarium/chipped/common/registry/ModItems`

