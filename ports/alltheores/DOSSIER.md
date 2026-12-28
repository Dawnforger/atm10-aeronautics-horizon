# Dossier: AllTheOres (`alltheores`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/alltheores-3.2.0_neoforge_1.21.1.jar`
- **SHA-512:** `91df44b657455ed9ea5d532f5ea8a75bb6d0eff452c70a3aef887b90a4da37e8cb2c60442181001c7a2b56d0e2c0e8e205256eb3327fd6e0f6c96f1a5f38f0c9`
- **Size:** 1,645,297 bytes
- **Loader:** neoforge | **Version:** 3.2.0
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** thevortex, whatthedrunk, Satherov
- **URL:** -
- **Dependencies:** none
- **Totals:** 67 classes, 144 blockstates, 381 item models, 516 en_us lang keys

## Description

Commonly found modded ores in one easy spot!.
Brought to you by AllTheMods!

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/alltheores/`**: `recipe`: 1038, `advancement`: 372, `loot_table`: 121, `neoforge`: 51, `worldgen`: 35, `tags`: 1
- **`data/c/`**: `tags`: 387
- **`data/minecraft/`**: `tags`: 4

## Asset Inventory (`assets/`)

- **`assets/alltheores/`**: `models`: 526, `textures`: 343, `blockstates`: 144, `lang`: 10

## Recipe Types

- `minecraft:crafting_shaped`: 133
- `minecraft:crafting_shapeless`: 129
- `immersiveengineering:arc_furnace`: 121
- `immersiveengineering:metal_press`: 72
- `immersiveengineering:crusher`: 66
- `mekanism:enriching`: 66
- `actuallyadditions:crushing`: 63
- `minecraft:blasting`: 55
- `minecraft:smelting`: 55
- `mekanism:purifying`: 52
- `mekanism:injecting`: 52
- `enderio:sag_milling`: 51
- `mekanism:crushing`: 42
- `mekanism:dissolution`: 39
- `mekanism:crystallizing`: 13
- `mekanism:washing`: 13
- `enderio:alloy_smelting`: 9
- `immersiveengineering:alloy`: 6
- `mekanism:chemical_conversion`: 1

## Top Java Packages

- `net.allthemods.alltheores.content.blocks.sets.ato_sets` (10 classes)
- `net.allthemods.alltheores.content.blocks.ore` (7 classes)
- `net.allthemods.alltheores.content.blocks.sets.vanilla_sets` (4 classes)
- `net.allthemods.alltheores.content.items.mekanism` (4 classes)
- `net.allthemods.alltheores.datagen` (4 classes)
- `net.allthemods.alltheores.datagen.data` (4 classes)
- `net.allthemods.alltheores.datagen.data.recipe.immersiveengineering` (4 classes)
- `net.allthemods.alltheores.registry` (4 classes)
- `net.allthemods.alltheores.content.blocks.sets` (3 classes)
- `net.allthemods.alltheores.datagen.assets` (3 classes)
- `net.allthemods.alltheores.datagen.data.tags` (3 classes)
- `net.allthemods.alltheores` (2 classes)
- `net.allthemods.alltheores.datagen.data.recipe.enderio` (2 classes)
- `net.allthemods.alltheores.datagen.data.worldgen` (2 classes)
- `net.allthemods.alltheores.events` (2 classes)
- `net.allthemods.alltheores.compat.emi` (1 classes)
- `net.allthemods.alltheores.compat.jei` (1 classes)
- `net.allthemods.alltheores.content.fluids` (1 classes)
- `net.allthemods.alltheores.content.items` (1 classes)
- `net.allthemods.alltheores.datagen.assets.lang` (1 classes)

## Key Java Classes (Sample)

### recipes
- `net/allthemods/alltheores/datagen/data/recipe/actuallyadditions/ATOAACrushingRecipeProvider`
- `net/allthemods/alltheores/datagen/data/recipe/ATORecipeProvider`
- `net/allthemods/alltheores/datagen/data/recipe/enderio/ATOEIOAlloySmelterRecipeProvider`
- `net/allthemods/alltheores/datagen/data/recipe/enderio/ATOEIOSagMillRecipeProvider`
- `net/allthemods/alltheores/datagen/data/recipe/immersiveengineering/ATOIEAlloyRecipeProvider`
- `net/allthemods/alltheores/datagen/data/recipe/immersiveengineering/ATOIEArcFurnaceRecipeProvider`
- `net/allthemods/alltheores/datagen/data/recipe/immersiveengineering/ATOIECrusherRecipeProvider`
- `net/allthemods/alltheores/datagen/data/recipe/immersiveengineering/ATOIEMetalPressRecipeProvider`
- `net/allthemods/alltheores/datagen/data/recipe/mekanism/ATOMekanismRecipeProvider`

### config
- `net/allthemods/alltheores/datagen/data/worldgen/ATOConfiguredFeatureProvider`

### events
- `net/allthemods/alltheores/events/ClientEventHandler`

