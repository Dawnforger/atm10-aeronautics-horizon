# Dossier: Jumpy Boats (`jumpboat`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/jumpboat-1.21.0-1.0.5.jar`
- **SHA-512:** `3f8d2d66a3536a1628e4a25f112123c1c25d443e76c631227949d867f1905822ccce3329acc7d2a7d538ed994fd0a7f5d57e76943c4c5f1686e0ccdc574070ab`
- **Size:** 5,328 bytes
- **Loader:** neoforge | **Version:** 1.21.0-1.0.5
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** https://www.curseforge.com/minecraft/mc-mods/jumpy-boats
- **Dependencies:** none
- **Totals:** 4 classes, 0 blockstates, 0 item models, 0 en_us lang keys

## Description

Makes it possible to jump a little while in a boat to transition from water to ground.

See if you can find a boat.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Top Java Packages

- `cy.jdkdigital.jumpboat` (3 classes)
- `cy.jdkdigital.jumpboat.mixin` (1 classes)

## Key Java Classes (Sample)

### config
- `cy/jdkdigital/jumpboat/Config`

### events
- `cy/jdkdigital/jumpboat/mixin/MixinBoat`

