# Dossier: Camol (`camol`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/camol-1.21.1-0.4.0.jar`
- **SHA-512:** `99bb194ff121b456ed278f4b8cc614fadee7f001298cac844fb1121e93a8b6222d3cd77e729ead7cd0e409e8763528373c72675c43eab3c77a47fcb90bf801c0`
- **Size:** 69,546 bytes
- **Loader:** neoforge | **Version:** 1.21.1-0.4.0
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn
- **URL:** -
- **Dependencies:** sable
- **Totals:** 31 classes, 0 blockstates, 3 item models, 10 en_us lang keys

## Description

Camouflage blocks

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/camol/`**: `recipe`: 5, `advancement`: 3, `tags`: 2

## Asset Inventory (`assets/`)

- **`assets/camol/`**: `lang`: 3, `models`: 3, `textures`: 1

## Recipe Types

- `camol:convert_camo_crafting`: 2
- `camol:simple_camo_crafting`: 2
- `minecraft:crafting_shaped`: 1

## Top Java Packages

- `cy.jdkdigital.camol.datagen` (5 classes)
- `cy.jdkdigital.camol.event` (5 classes)
- `cy.jdkdigital.camol.common.recipe` (4 classes)
- `cy.jdkdigital.camol` (3 classes)
- `cy.jdkdigital.camol.mixin` (3 classes)
- `cy.jdkdigital.camol.utils` (3 classes)
- `cy.jdkdigital.camol.mixin.compat.sable` (2 classes)
- `cy.jdkdigital.camol.network` (2 classes)
- `cy.jdkdigital.camol.client.render` (1 classes)
- `cy.jdkdigital.camol.common.block` (1 classes)
- `cy.jdkdigital.camol.common.block.entity` (1 classes)
- `cy.jdkdigital.camol.common.item` (1 classes)

## Key Java Classes (Sample)

### blocks
- `cy/jdkdigital/camol/common/block/CamoConfiguratorBlock`
- `cy/jdkdigital/camol/common/block/entity/CamoConfiguratorBlockEntity`

### config
- `cy/jdkdigital/camol/common/block/CamoConfiguratorBlock`
- `cy/jdkdigital/camol/common/block/entity/CamoConfiguratorBlockEntity`

### block_entities
- `cy/jdkdigital/camol/common/block/entity/CamoConfiguratorBlockEntity`

### entities
- `cy/jdkdigital/camol/common/block/entity/CamoConfiguratorBlockEntity`

### items
- `cy/jdkdigital/camol/common/item/CamoItem`

### recipes
- `cy/jdkdigital/camol/common/recipe/ConvertCamoCraftingRecipe`
- `cy/jdkdigital/camol/common/recipe/SimpleCamoCraftingRecipe`

### events
- `cy/jdkdigital/camol/event/ClientEventHandler`
- `cy/jdkdigital/camol/event/ClientModEventHandler`
- `cy/jdkdigital/camol/event/EventHandler`
- `cy/jdkdigital/camol/event/ModEventHandler`
- `cy/jdkdigital/camol/mixin/CamolMixinPlugin`
- `cy/jdkdigital/camol/mixin/compat/sable/MixinSubLevelAssemblyHelper`
- `cy/jdkdigital/camol/mixin/compat/sable/MixinSubLevelPlayerChunkSender`
- `cy/jdkdigital/camol/mixin/MixinBlock`
- `cy/jdkdigital/camol/mixin/MixinBlockState`

### network
- `cy/jdkdigital/camol/network/ClearCamoData`
- `cy/jdkdigital/camol/network/SyncChunkCamoData`

