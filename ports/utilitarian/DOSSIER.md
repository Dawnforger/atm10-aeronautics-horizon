# Dossier: Utilitarian (`utilitarian`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/utilitarian-1.21.1-0.19.2.jar`
- **SHA-512:** `e12558d534567c00223dfe1249d1f4b596acd79b73f12762ee981f5316f3a39233446bea16e00e5a9e10189edb2dbe941842622bc0a6d701193bf3e180b4264c`
- **Size:** 623,325 bytes
- **Loader:** neoforge | **Version:** 1.21.1-0.19.2
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** -
- **Dependencies:** letmedespawn
- **Totals:** 70 classes, 51 blockstates, 60 item models, 111 en_us lang keys

## Description

Various features and changes to the base game.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/actuallyadditions/`**: `tags`: 1
- **`data/c/`**: `tags`: 2
- **`data/curios/`**: `tags`: 1
- **`data/minecraft/`**: `advancement`: 48, `recipe`: 48, `tags`: 9
- **`data/neoforge/`**: `data_maps`: 1
- **`data/utilitarian/`**: `advancement`: 324, `recipe`: 324, `loot_table`: 50, `tags`: 17, `damage_type`: 2

## Asset Inventory (`assets/`)

- **`assets/minecraft/`**: `atlases`: 1
- **`assets/utilitarian/`**: `models`: 91, `blockstates`: 51, `textures`: 30, `lang`: 5

## Recipe Types

- `minecraft:crafting_shapeless`: 195
- `minecraft:crafting_shaped`: 170
- `minecraft:blasting`: 3
- `minecraft:smelting`: 3
- `minecraft:campfire_cooking`: 1

## Top Java Packages

- `cy.jdkdigital.utilitarian.common.block` (17 classes)
- `cy.jdkdigital.utilitarian.data` (11 classes)
- `cy.jdkdigital.utilitarian.common.item` (7 classes)
- `cy.jdkdigital.utilitarian.module` (7 classes)
- `cy.jdkdigital.utilitarian.common.block.entity` (6 classes)
- `cy.jdkdigital.utilitarian.mixin` (5 classes)
- `cy.jdkdigital.utilitarian.event` (4 classes)
- `cy.jdkdigital.utilitarian.logger` (4 classes)
- `cy.jdkdigital.utilitarian` (3 classes)
- `cy.jdkdigital.utilitarian.client.render.block` (1 classes)
- `cy.jdkdigital.utilitarian.common.entity` (1 classes)
- `cy.jdkdigital.utilitarian.integration` (1 classes)
- `cy.jdkdigital.utilitarian.mixin.client` (1 classes)
- `cy.jdkdigital.utilitarian.network` (1 classes)
- `cy.jdkdigital.utilitarian.util` (1 classes)

## Key Java Classes (Sample)

### blocks
- `cy/jdkdigital/utilitarian/client/render/block/NoSolicitingBannerRenderer`
- `cy/jdkdigital/utilitarian/common/block/AngelBlock`
- `cy/jdkdigital/utilitarian/common/block/CursedGrrassBlock`
- `cy/jdkdigital/utilitarian/common/block/DritBlock`
- `cy/jdkdigital/utilitarian/common/block/entity/FluidHopperBlockEntity`
- `cy/jdkdigital/utilitarian/common/block/entity/NoSolicitingBannerBlockEntity`
- `cy/jdkdigital/utilitarian/common/block/entity/RedstoneClockBlockEntity`
- `cy/jdkdigital/utilitarian/common/block/entity/TPSMeterBlockEntity`
- `cy/jdkdigital/utilitarian/common/block/entity/WellBehavedDropperBlockEntity`
- `cy/jdkdigital/utilitarian/common/block/FluidHopperBlock`
- `cy/jdkdigital/utilitarian/common/block/GrrassBlock`
- `cy/jdkdigital/utilitarian/common/block/LapisLampBlock`
- `cy/jdkdigital/utilitarian/common/block/MagnetBlock`
- `cy/jdkdigital/utilitarian/common/block/MufflerBlock`
- `cy/jdkdigital/utilitarian/common/block/NoRaiderBlock`
- `cy/jdkdigital/utilitarian/common/block/NoSolicitingBanner`
- `cy/jdkdigital/utilitarian/common/block/NoSolicitingWallBanner`
- `cy/jdkdigital/utilitarian/common/block/RedstoneClockBlock`
- `cy/jdkdigital/utilitarian/common/block/SnadBlock`
- `cy/jdkdigital/utilitarian/common/block/SolicitingCarpet`
- `cy/jdkdigital/utilitarian/common/block/SoulSnadBlock`
- `cy/jdkdigital/utilitarian/common/block/TPSMeter`
- `cy/jdkdigital/utilitarian/common/block/WellBehavedDropperBlock`

### block_entities
- `cy/jdkdigital/utilitarian/common/block/entity/FluidHopperBlockEntity`
- `cy/jdkdigital/utilitarian/common/block/entity/NoSolicitingBannerBlockEntity`
- `cy/jdkdigital/utilitarian/common/block/entity/RedstoneClockBlockEntity`
- `cy/jdkdigital/utilitarian/common/block/entity/TPSMeterBlockEntity`
- `cy/jdkdigital/utilitarian/common/block/entity/WellBehavedDropperBlockEntity`
- `cy/jdkdigital/utilitarian/common/entity/RisingBlockEntity`

### entities
- `cy/jdkdigital/utilitarian/common/block/entity/FluidHopperBlockEntity`
- `cy/jdkdigital/utilitarian/common/block/entity/NoSolicitingBannerBlockEntity`
- `cy/jdkdigital/utilitarian/common/block/entity/RedstoneClockBlockEntity`
- `cy/jdkdigital/utilitarian/common/block/entity/TPSMeterBlockEntity`
- `cy/jdkdigital/utilitarian/common/block/entity/WellBehavedDropperBlockEntity`
- `cy/jdkdigital/utilitarian/common/entity/RisingBlockEntity`

### items
- `cy/jdkdigital/utilitarian/common/item/AngelBlockItem`
- `cy/jdkdigital/utilitarian/common/item/RestrainingOrder`
- `cy/jdkdigital/utilitarian/common/item/SlimeBucketItem`
- `cy/jdkdigital/utilitarian/common/item/TPSMeterItem`
- `cy/jdkdigital/utilitarian/common/item/TrowelItem`
- `cy/jdkdigital/utilitarian/common/item/UnnameTagItem`
- `cy/jdkdigital/utilitarian/common/item/YankingRopeItem`

### config
- `cy/jdkdigital/utilitarian/Config`

### events
- `cy/jdkdigital/utilitarian/event/ClientEvents`
- `cy/jdkdigital/utilitarian/event/ClientModEvents`
- `cy/jdkdigital/utilitarian/event/EventHandler`
- `cy/jdkdigital/utilitarian/event/ModEventHandler`
- `cy/jdkdigital/utilitarian/mixin/client/MixinSpellParticle`
- `cy/jdkdigital/utilitarian/mixin/MixinCryingObsidianBlock`
- `cy/jdkdigital/utilitarian/mixin/MixinFarmBlock`
- `cy/jdkdigital/utilitarian/mixin/MixinMob`
- `cy/jdkdigital/utilitarian/mixin/MixinServerAdvancementManager`
- `cy/jdkdigital/utilitarian/mixin/UtilitarianMixinPlugin`

### network
- `cy/jdkdigital/utilitarian/network/SyncMufflerData`

