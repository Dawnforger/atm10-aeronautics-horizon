# Dossier: Mama's MerryMaking (`merrymaking`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/merrymaking-1.21.1-17.jar`
- **SHA-512:** `07812b79df0a7d710bcbd2751a3b777e938be0b0c27add49ac91f98427b354d4a2493569d77ce0cbe0e01a040cee126c1fafcfd1113f3929e5f47167da9c1707`
- **Size:** 21,965,617 bytes
- **Loader:** neoforge | **Version:** 1.21.1-17
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** MamaIles, textures by Burack
- **URL:** -
- **Dependencies:** none
- **Totals:** 150 classes, 467 blockstates, 474 item models, 472 en_us lang keys

## Description

Mama's MerryMaking is a festive Christmas and Holiday mod that adds content to your Minecraft world. Celebrate the season in-game!

For mod content info, how-tos, recipes, and more, visit: https://mamailes.com/merrymaking/winter.html

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/merrymaking/`**: `advancement`: 382, `recipe`: 382, `loot_table`: 369, `loot_modifiers`: 30, `worldgen`: 4, `neoforge`: 3, `jukebox_song`: 2, `patchouli_books`: 1
- **`data/minecraft/`**: `advancement`: 24, `recipe`: 24, `tags`: 19
- **`data/neoforge/`**: `data_maps`: 1, `loot_modifiers`: 1

## Asset Inventory (`assets/`)

- **`assets/merrymaking/`**: `models`: 1909, `blockstates`: 467, `textures`: 410, `patchouli_books`: 48, `geo`: 5, `animations`: 3, `sounds`: 3, `lang`: 1, `sounds.json`: 1

## Recipe Types

- `minecraft:crafting_shapeless`: 291
- `minecraft:crafting_shaped`: 88
- `minecraft:smithing_transform`: 24
- `minecraft:smelting`: 3

## Top Java Packages

- `com.mamailes.merrymaking.block.deco.lights` (24 classes)
- `com.mamailes.merrymaking.data` (18 classes)
- `com.mamailes.merrymaking.init` (15 classes)
- `com.mamailes.merrymaking.block.deco` (13 classes)
- `com.mamailes.merrymaking.block` (9 classes)
- `com.mamailes.merrymaking.block.deco.garland` (8 classes)
- `com.mamailes.merrymaking.block.tree` (6 classes)
- `com.mamailes.merrymaking.block.deco.hanukkah` (5 classes)
- `com.mamailes.merrymaking.block.deco.kwanzaa` (5 classes)
- `com.mamailes.merrymaking.block.food` (5 classes)
- `com.mamailes.merrymaking.block.mantel.logs` (4 classes)
- `com.mamailes.merrymaking.block.mantel` (4 classes)
- `com.mamailes.merrymaking.entity.client` (4 classes)
- `com.mamailes.merrymaking.item.armor` (4 classes)
- `com.mamailes.merrymaking.util` (4 classes)
- `com.mamailes.merrymaking.block.deco.base` (3 classes)
- `com.mamailes.merrymaking.item` (3 classes)
- `com.mamailes.merrymaking.block.deco.food` (2 classes)
- `com.mamailes.merrymaking.block.roof` (2 classes)
- `com.mamailes.merrymaking` (2 classes)

## Key Java Classes (Sample)

### blocks
- `com/mamailes/merrymaking/block/deco/base/ConnectedChristmasDecoBlock`
- `com/mamailes/merrymaking/block/deco/base/HorizontalDecoBlock`
- `com/mamailes/merrymaking/block/deco/food/TrayBlock`
- `com/mamailes/merrymaking/block/deco/garland/GarlandVerticalBlock`
- `com/mamailes/merrymaking/block/deco/garland/GarlandVerticalCornerBlock`
- `com/mamailes/merrymaking/block/deco/garland/GarlandVerticalCornerRightBlock`
- `com/mamailes/merrymaking/block/deco/garland/GarlandVerticalRight`
- `com/mamailes/merrymaking/block/deco/hanukkah/DreidelBlock`
- `com/mamailes/merrymaking/block/deco/hanukkah/GeltBlock`
- `com/mamailes/merrymaking/block/deco/hanukkah/MenorahBlock`
- `com/mamailes/merrymaking/block/deco/hanukkah/MenorahLitBlock`
- `com/mamailes/merrymaking/block/deco/kwanzaa/ChaliceBlock`
- `com/mamailes/merrymaking/block/deco/kwanzaa/KinaraBlock`
- `com/mamailes/merrymaking/block/deco/kwanzaa/MkekaBlock`
- `com/mamailes/merrymaking/block/deco/kwanzaa/MkekaWithKinaraBlock`
- `com/mamailes/merrymaking/block/deco/lights/ConnectingClassicMulti`
- `com/mamailes/merrymaking/block/deco/lights/ConnectingClassicWhite`
- `com/mamailes/merrymaking/block/deco/lights/ConnectingGarland`
- `com/mamailes/merrymaking/block/deco/lights/ConnectingGarlandMulti`
- `com/mamailes/merrymaking/block/deco/lights/ConnectingGarlandWhite`
- `com/mamailes/merrymaking/block/deco/lights/ConnectingIcicleMulti`
- `com/mamailes/merrymaking/block/deco/lights/ConnectingIcicleWhite`
- `com/mamailes/merrymaking/block/deco/lights/ConnectingMiniMulti`
- `com/mamailes/merrymaking/block/deco/lights/ConnectingMiniWhite`
- `com/mamailes/merrymaking/block/deco/lights/ConnectingTwinklingIcicleMulti`

### block_entities
- `com/mamailes/merrymaking/block/entity/ChristmasTreeBlockEntity`

### entities
- `com/mamailes/merrymaking/block/entity/ChristmasTreeBlockEntity`
- `com/mamailes/merrymaking/entity/ChristmasCreeperEntity`
- `com/mamailes/merrymaking/entity/client/AntlersArmorRenderer`
- `com/mamailes/merrymaking/entity/client/ChristmasCreeperRenderer`
- `com/mamailes/merrymaking/entity/client/MMClientListener`
- `com/mamailes/merrymaking/entity/client/SantaArmorRenderer`
- `com/mamailes/merrymaking/entity/test/FlyingReindeerEntity`

### config
- `com/mamailes/merrymaking/config/MerryMakingConfig`
- `com/mamailes/merrymaking/init/MMConfiguredFeatures`
- `com/mamailes/merrymaking/init/MMTreeConfigurations`

### events
- `com/mamailes/merrymaking/event/MMEntityEvents`

### items
- `com/mamailes/merrymaking/init/MMItems`
- `com/mamailes/merrymaking/item/armor/AntlersArmorItemNew`
- `com/mamailes/merrymaking/item/armor/SantaArmorItemNew`
- `com/mamailes/merrymaking/item/DrinkItem`
- `com/mamailes/merrymaking/item/MintBottleItem`
- `com/mamailes/merrymaking/item/MugCocoaItem`

