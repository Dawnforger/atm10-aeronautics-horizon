# Dossier: Dyenamics (`dyenamics`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/dyenamics-1.21.1-3.5.0.jar`
- **SHA-512:** `276fc939ea4d9b19503d5a34d74240b020efba481b46704193a71aae52705fdcd70e6e419007a0338a945ee11a320239543f580e5af56afa1fad99f438b23d6d`
- **Size:** 1,207,216 bytes
- **Loader:** neoforge | **Version:** 1.21.1-3.5.0
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** LobsterJonn, Hekera, Reda, Cait
- **URL:** -
- **Dependencies:** none
- **Totals:** 58 classes, 270 blockstates, 252 item models, 253 en_us lang keys

## Description

Minecraft gets dyenamic! Contains various dye options for colorful gameplay!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 102
- **`data/dyenamics/`**: `recipe`: 327, `loot_table`: 288, `advancement`: 252, `tags`: 1
- **`data/minecraft/`**: `tags`: 18
- **`data/thermal/`**: `tags`: 2

## Asset Inventory (`assets/`)

- **`assets/dyenamics/`**: `models`: 667, `blockstates`: 270, `textures`: 270, `lang`: 4

## Recipe Types

- `minecraft:crafting_shaped`: 126
- `minecraft:crafting_shapeless`: 125
- `cucumber:shaped_no_mirror`: 36
- `minecraft:smelting`: 19
- `thermal:centrifuge`: 18
- `dyenamics:armor_coloring`: 1
- `dyenamics:firework_star`: 1
- `dyenamics:shulker_box_coloring`: 1

## Top Java Packages

- `cy.jdkdigital.dyenamics.data` (10 classes)
- `cy.jdkdigital.dyenamics.common.block` (7 classes)
- `cy.jdkdigital.dyenamics.common.item` (7 classes)
- `cy.jdkdigital.dyenamics.core.init` (6 classes)
- `cy.jdkdigital.dyenamics.core.util` (4 classes)
- `cy.jdkdigital.dyenamics.client.render.block` (3 classes)
- `cy.jdkdigital.dyenamics.client.render.item` (3 classes)
- `cy.jdkdigital.dyenamics.common.blockentity` (3 classes)
- `cy.jdkdigital.dyenamics.common.recipe` (3 classes)
- `cy.jdkdigital.dyenamics.mixin.client` (3 classes)
- `cy.jdkdigital.dyenamics.client.render.entity` (2 classes)
- `cy.jdkdigital.dyenamics.mixin` (2 classes)
- `cy.jdkdigital.dyenamics.client.util` (1 classes)
- `cy.jdkdigital.dyenamics.common.entity` (1 classes)
- `cy.jdkdigital.dyenamics.common.recipe.condition` (1 classes)
- `cy.jdkdigital.dyenamics.compat` (1 classes)
- `cy.jdkdigital.dyenamics` (1 classes)

## Key Java Classes (Sample)

### blocks
- `cy/jdkdigital/dyenamics/client/render/block/DyenamicBannerRenderer`
- `cy/jdkdigital/dyenamics/client/render/block/DyenamicBedRenderer`
- `cy/jdkdigital/dyenamics/client/render/block/DyenamicShulkerBoxBlockEntityRenderer`
- `cy/jdkdigital/dyenamics/common/block/DyenamicBannerBlock`
- `cy/jdkdigital/dyenamics/common/block/DyenamicBedBlock`
- `cy/jdkdigital/dyenamics/common/block/DyenamicCarpetBlock`
- `cy/jdkdigital/dyenamics/common/block/DyenamicShulkerBoxBlock`
- `cy/jdkdigital/dyenamics/common/block/DyenamicStainedGlassBlock`
- `cy/jdkdigital/dyenamics/common/block/DyenamicStainedGlassPane`
- `cy/jdkdigital/dyenamics/common/block/DyenamicWallBannerBlock`

### block_entities
- `cy/jdkdigital/dyenamics/client/render/block/DyenamicShulkerBoxBlockEntityRenderer`
- `cy/jdkdigital/dyenamics/common/blockentity/DyenamicBannerBlockEntity`
- `cy/jdkdigital/dyenamics/common/blockentity/DyenamicBedBlockEntity`
- `cy/jdkdigital/dyenamics/common/blockentity/DyenamicShulkerBoxBlockEntity`
- `cy/jdkdigital/dyenamics/core/init/BlockEntityInit`

### entities
- `cy/jdkdigital/dyenamics/client/render/entity/DyenamicSheepFurLayer`
- `cy/jdkdigital/dyenamics/client/render/entity/DyenamicSheepRenderer`
- `cy/jdkdigital/dyenamics/common/entity/DyenamicSheep`

### items
- `cy/jdkdigital/dyenamics/client/render/item/DyenamicBannerItemStackRenderer`
- `cy/jdkdigital/dyenamics/client/render/item/DyenamicBedItemStackRenderer`
- `cy/jdkdigital/dyenamics/client/render/item/DyenamicShulkerBoxItemStackRenderer`
- `cy/jdkdigital/dyenamics/common/item/DyenamicBannerItem`
- `cy/jdkdigital/dyenamics/common/item/DyenamicBedBlockItem`
- `cy/jdkdigital/dyenamics/common/item/DyenamicDyeItem`
- `cy/jdkdigital/dyenamics/common/item/DyenamicShulkerBlockItem`

### events
- `cy/jdkdigital/dyenamics/client/util/ClientSetupEvents`
- `cy/jdkdigital/dyenamics/core/util/EventHandler`
- `cy/jdkdigital/dyenamics/core/util/ModEventHandler`
- `cy/jdkdigital/dyenamics/mixin/client/MixinCatCollarLayer`
- `cy/jdkdigital/dyenamics/mixin/client/MixinLlamaDecorLayer`
- `cy/jdkdigital/dyenamics/mixin/client/MixinWolfCollarLayer`
- `cy/jdkdigital/dyenamics/mixin/MixinCat`
- `cy/jdkdigital/dyenamics/mixin/MixinWolf`

### recipes
- `cy/jdkdigital/dyenamics/common/recipe/condition/LazyCondition`
- `cy/jdkdigital/dyenamics/common/recipe/DyenamicArmorColoringRecipe`
- `cy/jdkdigital/dyenamics/common/recipe/DyenamicFireworkStarRecipe`
- `cy/jdkdigital/dyenamics/common/recipe/DyenamicShulkerBoxColoringRecipe`

