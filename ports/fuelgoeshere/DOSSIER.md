# Dossier: Fuel Goes Here (`fuelgoeshere`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/fuelgoeshere-1.21.1-1.2.0.jar`
- **SHA-512:** `bbd0906d1314e6536b880e5097dca5c22258002d09aa47a06a070bfb37841b612733188e3ceded26ba9f90f88df60d04e854e357d60eef7d326c1f881a2dc7e2`
- **Size:** 7,564 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.2.0
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** -
- **Dependencies:** none
- **Totals:** 4 classes, 0 blockstates, 0 item models, 0 en_us lang keys

## Description

Fuel should go to the fuel slot first even when there's a smelting recipe for it.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/fuelgoeshere/`**: `tags`: 1

## Top Java Packages

- `cy.jdkdigital.fuelgoeshere.mixin` (2 classes)
- `cy.jdkdigital.fuelgoeshere` (1 classes)
- `cy.jdkdigital.fuelgoeshere.init` (1 classes)

## Key Java Classes (Sample)

### events
- `cy/jdkdigital/fuelgoeshere/mixin/MixinAbstractFurnaceMenu`
- `cy/jdkdigital/fuelgoeshere/mixin/MixinBlockIronFurnaceContainerBase`

