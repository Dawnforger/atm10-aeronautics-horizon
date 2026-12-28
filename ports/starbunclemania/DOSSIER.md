# Dossier: Starbunclemania (`starbunclemania`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/starbunclemania-1.21.1-1.5.9.jar`
- **SHA-512:** `271648189405894a96da2a292b2a5403f96aa293a694ebee513c1b26f5688dcf7e7300ecf0bf650a7ff8750a4322e543093445760e517547dc8655dbc166b4d2`
- **Size:** 726,370 bytes
- **Loader:** neoforge | **Version:** ${file.jarVersion}
- **License:** GNU Lesser General Public License v3.0 → **Policy:** `ARR_USE_JAR`
- **Authors:** Alexthw
- **URL:** https://github.com/Alexthw46/StarbuncleMania/issues
- **Dependencies:** ars_nouveau
- **Totals:** 142 classes, 11 blockstates, 41 item models, 150 en_us lang keys

## Description

Starbuncles will conquer the world

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/ars_nouveau/`**: `advancement`: 12
- **`data/c/`**: `tags`: 1
- **`data/curios/`**: `tags`: 1
- **`data/mekanism/`**: `data_maps`: 1, `tags`: 1
- **`data/minecraft/`**: `tags`: 1
- **`data/starbunclemania/`**: `recipe`: 34, `advancement`: 21, `loot_table`: 9, `curios`: 1

## Asset Inventory (`assets/`)

- **`assets/ars_nouveau/`**: `patchouli_books`: 15, `textures`: 8, `geo`: 7, `animations`: 3
- **`assets/starbunclemania/`**: `models`: 62, `textures`: 46, `blockstates`: 11, `lang`: 3, `animations`: 1, `geo`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 15
- `minecraft:crafting_shapeless`: 6
- `starbunclemania:fluid_sourcelink`: 6
- `ars_nouveau:enchanting_apparatus`: 3
- `ars_nouveau:glyph`: 2
- `ars_nouveau:dye`: 1
- `mekanism:rotary`: 1

## Top Java Packages

- `alexthw.starbunclemania.datagen` (17 classes)
- `alexthw.starbunclemania.common.item.cosmetic` (16 classes)
- `alexthw.starbunclemania.client` (13 classes)
- `alexthw.starbunclemania.common.block.wixie_stations` (13 classes)
- `alexthw.starbunclemania` (9 classes)
- `alexthw.starbunclemania.wixie` (9 classes)
- `alexthw.starbunclemania.common.block.fluids` (8 classes)
- `alexthw.starbunclemania.registry` (7 classes)
- `alexthw.starbunclemania.mixin` (6 classes)
- `alexthw.starbunclemania.starbuncle` (5 classes)
- `alexthw.starbunclemania.common` (4 classes)
- `alexthw.starbunclemania.common.item` (4 classes)
- `alexthw.starbunclemania.common.data` (3 classes)
- `alexthw.starbunclemania.starbuncle.energy` (3 classes)
- `alexthw.starbunclemania.starbuncle.fluid` (3 classes)
- `alexthw.starbunclemania.starbuncle.gas` (3 classes)
- `alexthw.starbunclemania.starbuncle.trash` (3 classes)
- `alexthw.starbunclemania.glyph` (2 classes)
- `alexthw.starbunclemania.jei` (2 classes)
- `alexthw.starbunclemania.recipe` (2 classes)

## Key Java Classes (Sample)

### events
- `alexthw/starbunclemania/client/ClientHandler`
- `alexthw/starbunclemania/common/block/fluids/MixinFluidProvider`
- `alexthw/starbunclemania/EventHandler`
- `alexthw/starbunclemania/mixin/MobJarCapability`
- `alexthw/starbunclemania/mixin/MobJarRendererMixin`
- `alexthw/starbunclemania/mixin/StarbyBrainFix`
- `alexthw/starbunclemania/mixin/WixieCauldronTileAccessor`
- `alexthw/starbunclemania/mixin/WixieCharmMixin`

### blocks
- `alexthw/starbunclemania/common/block/BlockItemWTooltip`
- `alexthw/starbunclemania/common/block/fluids/FluidSourcelinkBlock`
- `alexthw/starbunclemania/common/block/fluids/FluidSourcelinkTile`
- `alexthw/starbunclemania/common/block/fluids/LiquidJarBlock`
- `alexthw/starbunclemania/common/block/fluids/LiquidJarTile`
- `alexthw/starbunclemania/common/block/fluids/MixinFluidProvider`
- `alexthw/starbunclemania/common/block/fluids/SourceCondenserBlock`
- `alexthw/starbunclemania/common/block/fluids/SourceCondenserTile`
- `alexthw/starbunclemania/common/block/wixie_stations/CrucibleWixieCauldron`
- `alexthw/starbunclemania/common/block/wixie_stations/CrucibleWixieCauldronTile`
- `alexthw/starbunclemania/common/block/wixie_stations/CuttingWixieCauldron`
- `alexthw/starbunclemania/common/block/wixie_stations/CuttingWixieCauldronTile`
- `alexthw/starbunclemania/common/block/wixie_stations/FarmerPotWixieCauldron`
- `alexthw/starbunclemania/common/block/wixie_stations/FarmerPotWixieCauldronTile`
- `alexthw/starbunclemania/common/block/wixie_stations/MixerWixieCauldron`
- `alexthw/starbunclemania/common/block/wixie_stations/MixerWixieCauldronTile`
- `alexthw/starbunclemania/common/block/wixie_stations/SmeltingWixieCauldron`
- `alexthw/starbunclemania/common/block/wixie_stations/SmeltingWixieCauldronTile`
- `alexthw/starbunclemania/common/block/wixie_stations/StonecutterWixieCauldron`
- `alexthw/starbunclemania/common/block/wixie_stations/StonecutterWixieCauldronTile`

### items
- `alexthw/starbunclemania/common/item/cosmetic/AbstractCosmeticItem`
- `alexthw/starbunclemania/common/item/cosmetic/ArchitectHat`
- `alexthw/starbunclemania/common/item/cosmetic/ChefHat`
- `alexthw/starbunclemania/common/item/cosmetic/ExampleCosmetic`
- `alexthw/starbunclemania/common/item/cosmetic/MinerHat`
- `alexthw/starbunclemania/common/item/cosmetic/PlayerCurioCosmetic`
- `alexthw/starbunclemania/common/item/cosmetic/ProfHat`
- `alexthw/starbunclemania/common/item/cosmetic/RRobinHat`
- `alexthw/starbunclemania/common/item/cosmetic/StarbAABattery`
- `alexthw/starbunclemania/common/item/cosmetic/StarBalloon`
- `alexthw/starbunclemania/common/item/cosmetic/StarBin`
- `alexthw/starbunclemania/common/item/cosmetic/StarBucket`
- `alexthw/starbunclemania/common/item/cosmetic/StarbySaddle`
- `alexthw/starbunclemania/common/item/cosmetic/StarSword`
- `alexthw/starbunclemania/common/item/cosmetic/StarWand`
- `alexthw/starbunclemania/common/item/DirectionScroll`
- `alexthw/starbunclemania/common/item/FluidJarItem`
- `alexthw/starbunclemania/common/item/FluidScroll`
- `alexthw/starbunclemania/starbuncle/item/AdvancedItemTransportBehavior`
- `alexthw/starbunclemania/starbuncle/item/RRobinItemTransport`

### config
- `alexthw/starbunclemania/Configs`

### recipes
- `alexthw/starbunclemania/recipe/FluidSourcelinkRecipe`

## Nested JarJar Modules

- `META-INF/jarjar/sauce-1.21.1-0.0.40.82.jar` — `sauce` (100 classes, license: GNU Lesser General Public License v3.0)

