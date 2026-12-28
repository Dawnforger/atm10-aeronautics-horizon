# Dossier: Blue Flame Burning (`blueflame`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/blueflame-1.21.1-1.1.1.jar`
- **SHA-512:** `3e0aa7dec4fd0654501348bffc84897854616fe1524bc401aa709f5374c190e1e9dcb87ff99dfeb1a5acab987a1893ed9cfafc10bb228e02efc7ff78cb22d9e7`
- **Size:** 17,921 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.1.1
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** -
- **Dependencies:** none
- **Totals:** 11 classes, 0 blockstates, 0 item models, 0 en_us lang keys

## Description

Makes soul fire burn entities with a blue flame instead of regular flames.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/blueflame/`**: `tags`: 1

## Top Java Packages

- `cy.jdkdigital.blueflame.mixin` (4 classes)
- `cy.jdkdigital.blueflame.mixin.client` (2 classes)
- `cy.jdkdigital.blueflame` (1 classes)
- `cy.jdkdigital.blueflame.cap` (1 classes)
- `cy.jdkdigital.blueflame.client` (1 classes)
- `cy.jdkdigital.blueflame.init` (1 classes)
- `cy.jdkdigital.blueflame.network` (1 classes)

## Key Java Classes (Sample)

### events
- `cy/jdkdigital/blueflame/cap/BlueFlameHandler`
- `cy/jdkdigital/blueflame/mixin/client/MixinEntityRenderDispatcher`
- `cy/jdkdigital/blueflame/mixin/client/MixinScreenEffectRenderer`
- `cy/jdkdigital/blueflame/mixin/MixinAbstractArrow`
- `cy/jdkdigital/blueflame/mixin/MixinBaseFireBlock`
- `cy/jdkdigital/blueflame/mixin/MixinEntity`
- `cy/jdkdigital/blueflame/mixin/MixinZombie`

### network
- `cy/jdkdigital/blueflame/network/FirePacket`

