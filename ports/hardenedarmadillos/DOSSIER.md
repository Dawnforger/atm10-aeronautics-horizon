# Dossier: Hardened Armadillos (`hardenedarmadillos`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/hardenedarmadillos-1.21.1-0.2.0.jar`
- **SHA-512:** `a9215451dcbf424ec7fb1c2a13bbc327bd627f5b889aa001746953d6ce92b1f9ec25c18af160c487c84ce60df58ba433994b37b5084ea24dccd53cdff3600efe`
- **Size:** 10,389 bytes
- **Loader:** neoforge | **Version:** 1.21.1-0.2.0
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** https://www.curseforge.com/minecraft/mc-mods/jumpy-boats
- **Dependencies:** none
- **Totals:** 4 classes, 0 blockstates, 0 item models, 1 en_us lang keys

## Description

Makes the armadillos as hard as it's supposed to be by removing the option to brush off its armor.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/hardenedarmadillos/`**: `loot_modifiers`: 1
- **`data/neoforge/`**: `loot_modifiers`: 1

## Asset Inventory (`assets/`)

- **`assets/hardenedarmadillos/`**: `lang`: 1

## Top Java Packages

- `cy.jdkdigital.hardenedarmadillos.compat` (1 classes)
- `cy.jdkdigital.hardenedarmadillos` (1 classes)
- `cy.jdkdigital.hardenedarmadillos.loot` (1 classes)
- `cy.jdkdigital.hardenedarmadillos.mixin` (1 classes)

## Key Java Classes (Sample)

### events
- `cy/jdkdigital/hardenedarmadillos/mixin/MixinArmadillo`

