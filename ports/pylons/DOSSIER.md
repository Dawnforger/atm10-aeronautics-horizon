# Dossier: Pylons (`pylons`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/pylons-1.21.1-5.4.2.jar`
- **SHA-512:** `d3d2fa3e54cb7272ace62ab4719f86d8338daa2f41e4686cff9892e9abfe43f794bee14153596d8b076bbd7850aee79702f1b7638fe6b2322ec1d0b56d1c9a73`
- **Size:** 217,973 bytes
- **Loader:** neoforge | **Version:** 5.4.2
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** ?
- **URL:** https://www.curseforge.com/minecraft/mc-mods/pylons
- **Dependencies:** none
- **Totals:** 106 classes, 5 blockstates, 10 item models, 94 en_us lang keys

## Description

Utility Pylons

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/create/`**: `tags`: 1
- **`data/minecraft/`**: `tags`: 1
- **`data/pylons/`**: `recipe`: 31, `advancement`: 13, `loot_table`: 5

## Asset Inventory (`assets/`)

- **`assets/pylons/`**: `models`: 16, `textures`: 7, `blockstates`: 5, `lang`: 5

## Recipe Types

- `pylons:harvesting`: 18
- `minecraft:crafting_shaped`: 10
- `minecraft:crafting_shapeless`: 3

## Top Java Packages

- `net.permutated.pylons.util` (15 classes)
- `net.permutated.pylons.machines.base` (13 classes)
- `net.permutated.pylons.machines.harvester` (7 classes)
- `net.permutated.pylons` (6 classes)
- `net.permutated.pylons.item` (6 classes)
- `net.permutated.pylons.data.client` (5 classes)
- `net.permutated.pylons.data.server` (5 classes)
- `net.permutated.pylons.machines.expulsion` (5 classes)
- `net.permutated.pylons.machines.infusion` (5 classes)
- `net.permutated.pylons.machines.interdiction` (5 classes)
- `net.permutated.pylons.machines.protection` (5 classes)
- `net.permutated.pylons.recipe` (5 classes)
- `net.permutated.pylons.compat.teams` (4 classes)
- `net.permutated.pylons.components` (4 classes)
- `net.permutated.pylons.compat.dye` (3 classes)
- `net.permutated.pylons.network` (3 classes)
- `net.permutated.pylons.builder` (2 classes)
- `net.permutated.pylons.compat.harvest` (2 classes)
- `net.permutated.pylons.data` (2 classes)
- `net.permutated.pylons.events` (2 classes)

## Key Java Classes (Sample)

### config
- `net/permutated/pylons/ConfigManager`

### events
- `net/permutated/pylons/events/ClientEventHandler`
- `net/permutated/pylons/events/ModEventHandler`

### items
- `net/permutated/pylons/item/BlockFilterCard`
- `net/permutated/pylons/item/LifelessFilterCard`
- `net/permutated/pylons/item/MobFilterCard`
- `net/permutated/pylons/item/PlayerFilterCard`
- `net/permutated/pylons/item/PotionFilterCard`
- `net/permutated/pylons/item/package-info`

### network
- `net/permutated/pylons/network/PacketButtonClicked`
- `net/permutated/pylons/network/package-info`

### recipes
- `net/permutated/pylons/recipe/HarvestingRecipe`
- `net/permutated/pylons/recipe/HarvestingRecipeInput`
- `net/permutated/pylons/recipe/HarvestingRegistry`
- `net/permutated/pylons/recipe/package-info`

