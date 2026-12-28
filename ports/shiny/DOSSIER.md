# Dossier: Shiny! (`shiny`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/shiny-1.21.1-1.3.0.jar`
- **SHA-512:** `d5143ad5b88ce5202fd67e63c00953cbd735ce2aa4f88646cc2cec2f9497abd48e67958e8f31d8ec4ee5dd2711f95b6b26c082bbd893fd4e153604184668e513`
- **Size:** 971,120 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.3.0
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** -
- **Dependencies:** none
- **Totals:** 188 classes, 0 blockstates, 5 item models, 137 en_us lang keys

## Description

Ooooh shiny!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/minecraft/`**: `tags`: 25
- **`data/shiny/`**: `loot_tables`: 75, `data_maps`: 1

## Asset Inventory (`assets/`)

- **`assets/shiny/`**: `textures`: 236, `lucent`: 73, `models`: 5, `lang`: 3

## Top Java Packages

- `cy.jdkdigital.shiny.client.renderer.entity.layers` (83 classes)
- `cy.jdkdigital.shiny.client.renderer.entity` (77 classes)
- `cy.jdkdigital.shiny.common.entity` (10 classes)
- `cy.jdkdigital.shiny.data` (3 classes)
- `cy.jdkdigital.shiny.event` (3 classes)
- `cy.jdkdigital.shiny.init` (3 classes)
- `cy.jdkdigital.shiny` (3 classes)
- `cy.jdkdigital.shiny.client` (2 classes)
- `cy.jdkdigital.shiny.network` (2 classes)
- `cy.jdkdigital.shiny.common.datamap` (1 classes)
- `cy.jdkdigital.shiny.compat` (1 classes)

## Key Java Classes (Sample)

### network
- `cy/jdkdigital/shiny/client/ClientPayloadHandler`
- `cy/jdkdigital/shiny/network/ShinyDragonPayload`
- `cy/jdkdigital/shiny/network/ShinyNetwork`

### events
- `cy/jdkdigital/shiny/client/ClientPayloadHandler`
- `cy/jdkdigital/shiny/event/ClientEvents`
- `cy/jdkdigital/shiny/event/EventHandler`
- `cy/jdkdigital/shiny/event/ModEvents`

### entities
- `cy/jdkdigital/shiny/client/renderer/entity/layers/AllayShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/ArmadilloShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/ArmorStandShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/AxolotlShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/BatShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/BeeShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/BlazeShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/BoggedShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/BreezeShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/CamelShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/CatShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/CaveSpiderShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/ChestedHorseShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/ChickenShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/CodShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/CowShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/CreeperShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/DolphinShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/DrownedShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/ElderGuardianShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/EndermanShinyEyesLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/EndermanShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/EndermiteShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/EvokerShinyLayer`
- `cy/jdkdigital/shiny/client/renderer/entity/layers/FoxShinyLayer`

### items
- `cy/jdkdigital/shiny/init/ModItems`

### config
- `cy/jdkdigital/shiny/ShinyModConfig`

