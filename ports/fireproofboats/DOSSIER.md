# Dossier: Fireproof Boats (`fireproofboats`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/fireproofboats-1.21.1-1.0.4.jar`
- **SHA-512:** `9222f8abe4da9372e84f14be96f1f68991da93d07ce2552f9d0c197803d0ba86783ec42eed4b31328330c4baa8ea20cd35d40007b7a125f8582fed3c134deff8`
- **Size:** 39,734 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.0.4
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** -
- **Dependencies:** none
- **Totals:** 8 classes, 0 blockstates, 4 item models, 4 en_us lang keys

## Description

Makes boats made from nether wood fireproof, just like the planks they are made from, so you can boat on lava.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/fireproofboats/`**: `recipe`: 4

## Asset Inventory (`assets/`)

- **`assets/fireproofboats/`**: `models`: 4, `textures`: 4, `lang`: 1
- **`assets/minecraft/`**: `textures`: 4

## Recipe Types

- `minecraft:crafting_shaped`: 2
- `minecraft:crafting_shapeless`: 2

## Top Java Packages

- `cy.jdkdigital.fireproofboats` (4 classes)
- `cy.jdkdigital.fireproofboats.mixin` (3 classes)
- `cy.jdkdigital.fireproofboats.client` (1 classes)

## Key Java Classes (Sample)

### config
- `cy/jdkdigital/fireproofboats/Config`

### events
- `cy/jdkdigital/fireproofboats/mixin/MixinBoat`
- `cy/jdkdigital/fireproofboats/mixin/MixinBoatType`
- `cy/jdkdigital/fireproofboats/mixin/MixinChestBoat`

