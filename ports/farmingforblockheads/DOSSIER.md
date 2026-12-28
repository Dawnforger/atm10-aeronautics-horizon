# Dossier: Farming for Blockheads (`farmingforblockheads`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/farmingforblockheads-neoforge-1.21.1-21.1.14.jar`
- **SHA-512:** `38628c6d662081c8c21a3316e3219ac1f353f7ed8084c316c6d039e955b1631963a5b48cc255b6650aa909b280d39e4af5a21e933b4e9e69486b0ca3414dc205`
- **Size:** 895,570 bytes
- **Loader:** neoforge | **Version:** 21.1.14
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** BlayTheNinth
- **URL:** https://mods.twelveiterations.com/minecraft/farming-for-blockheads
- **Dependencies:** balm
- **Totals:** 81 classes, 8 blockstates, 11 item models, 55 en_us lang keys

## Description

Adds a seed market with a search bar and a scrolling grid and more farming utilities.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/actuallyadditions/`**: `market_presets`: 1
- **`data/ars_elemental/`**: `market_presets`: 2
- **`data/ars_nouveau/`**: `market_presets`: 2
- **`data/betterendforge/`**: `market_presets`: 4
- **`data/betternether/`**: `market_presets`: 4
- **`data/biomesoplenty/`**: `market_presets`: 4
- **`data/biomeswevegone/`**: `market_presets`: 3
- **`data/buzzier_bees/`**: `market_presets`: 1
- **`data/byg/`**: `market_presets`: 3
- **`data/c/`**: `tags`: 1
- **`data/cinderscapes/`**: `market_presets`: 2
- **`data/corn_delight/`**: `market_presets`: 2
- **`data/create/`**: `market_presets`: 1
- **`data/croptopia/`**: `market_presets`: 2
- **`data/culturaldelights/`**: `market_presets`: 2
- **`data/endergetic/`**: `market_presets`: 1
- **`data/expandeddelight/`**: `market_presets`: 2
- **`data/extradelight/`**: `market_presets`: 2
- **`data/farmersdelight/`**: `market_presets`: 5
- **`data/farmingforblockheads/`**: `recipe`: 751, `loot_table`: 8, `tags`: 8, `advancement`: 6, `market_categories`: 4, `market_presets`: 1
- **`data/fruitsdelight/`**: `market_presets`: 2
- **`data/ic2/`**: `market_presets`: 1
- **`data/minecolonies/`**: `market_presets`: 1
- **`data/minecraft/`**: `recipe`: 65, `market_presets`: 10, `tags`: 3
- **`data/minecraft_earth_mod/`**: `market_presets`: 1
- **`data/mynethersdelight/`**: `market_presets`: 1
- **`data/nethers_delight/`**: `market_presets`: 1
- **`data/outer_end/`**: `market_presets`: 1
- **`data/pamhc2crops/`**: `market_presets`: 1
- **`data/pamhc2trees/`**: `market_presets`: 1
- **`data/quark/`**: `market_presets`: 1
- **`data/rusticdelight/`**: `market_presets`: 2
- **`data/simplefarming/`**: `market_presets`: 2
- **`data/supplementaries/`**: `market_presets`: 1
- **`data/theabyss/`**: `market_presets`: 2
- **`data/thermal/`**: `market_presets`: 1
- **`data/trailandtales_delight/`**: `market_presets`: 2
- **`data/tropicraft/`**: `market_presets`: 4
- **`data/twilightforest/`**: `market_presets`: 3
- **`data/youkaishomecoming/`**: `market_presets`: 2

## Asset Inventory (`assets/`)

- **`assets/farmingforblockheads/`**: `models`: 25, `textures`: 18, `lang`: 9, `blockstates`: 8, `sounds.json`: 1, `sounds`: 1

## Recipe Types

- `farmingforblockheads:market`: 810
- `minecraft:crafting_shaped`: 6

## Top Java Packages

- `net.blay09.mods.farmingforblockheads.api` (9 classes)
- `net.blay09.mods.farmingforblockheads.menu` (8 classes)
- `net.blay09.mods.farmingforblockheads.registry` (8 classes)
- `net.blay09.mods.farmingforblockheads` (7 classes)
- `net.blay09.mods.farmingforblockheads.block.entity` (6 classes)
- `net.blay09.mods.farmingforblockheads.block` (5 classes)
- `net.blay09.mods.farmingforblockheads.client` (5 classes)
- `net.blay09.mods.farmingforblockheads.client.render` (4 classes)
- `net.blay09.mods.farmingforblockheads.entity` (4 classes)
- `net.blay09.mods.farmingforblockheads.network` (4 classes)
- `net.blay09.mods.farmingforblockheads.recipe` (4 classes)
- `net.blay09.mods.farmingforblockheads.compat.emi` (3 classes)
- `net.blay09.mods.farmingforblockheads.compat.jei` (3 classes)
- `net.blay09.mods.farmingforblockheads.item` (3 classes)
- `net.blay09.mods.farmingforblockheads.tag` (2 classes)
- `net.blay09.mods.farmingforblockheads.client.gui.screen` (1 classes)
- `net.blay09.mods.farmingforblockheads.client.gui.widget` (1 classes)
- `net.blay09.mods.farmingforblockheads.compat` (1 classes)
- `net.blay09.mods.farmingforblockheads.loot` (1 classes)
- `net.blay09.mods.farmingforblockheads.mixin` (1 classes)

## Key Java Classes (Sample)

### config
- `net/blay09/mods/farmingforblockheads/FarmingForBlockheadsConfig`
- `net/blay09/mods/farmingforblockheads/FarmingForBlockheadsConfigData`

### events
- `net/blay09/mods/farmingforblockheads/FarmlandHandler`
- `net/blay09/mods/farmingforblockheads/api/FeedingTroughEvent`
- `net/blay09/mods/farmingforblockheads/api/IMarketRegistryDefaultHandler`
- `net/blay09/mods/farmingforblockheads/mixin/FarmBlockAccessor`

### blocks
- `net/blay09/mods/farmingforblockheads/block/ChickenNestBlock`
- `net/blay09/mods/farmingforblockheads/block/FeedingTroughBlock`
- `net/blay09/mods/farmingforblockheads/block/FertilizedFarmlandBlock`
- `net/blay09/mods/farmingforblockheads/block/MarketBlock`
- `net/blay09/mods/farmingforblockheads/block/ModBlocks`
- `net/blay09/mods/farmingforblockheads/block/entity/ChickenNestBlockEntity`
- `net/blay09/mods/farmingforblockheads/block/entity/FeedingTroughBlockEntity`
- `net/blay09/mods/farmingforblockheads/block/entity/MarketBlockEntity`
- `net/blay09/mods/farmingforblockheads/block/entity/ModBlockEntities`

### block_entities
- `net/blay09/mods/farmingforblockheads/block/entity/ChickenNestBlockEntity`
- `net/blay09/mods/farmingforblockheads/block/entity/FeedingTroughBlockEntity`
- `net/blay09/mods/farmingforblockheads/block/entity/MarketBlockEntity`

### entities
- `net/blay09/mods/farmingforblockheads/block/entity/ChickenNestBlockEntity`
- `net/blay09/mods/farmingforblockheads/block/entity/FeedingTroughBlockEntity`
- `net/blay09/mods/farmingforblockheads/block/entity/MarketBlockEntity`
- `net/blay09/mods/farmingforblockheads/block/entity/ModBlockEntities`
- `net/blay09/mods/farmingforblockheads/entity/MerchantEntity`
- `net/blay09/mods/farmingforblockheads/entity/MerchantGoal`
- `net/blay09/mods/farmingforblockheads/entity/ModEntities`

### menus_screens
- `net/blay09/mods/farmingforblockheads/client/gui/screen/MarketScreen`
- `net/blay09/mods/farmingforblockheads/client/gui/widget/MarketFilterButton`
- `net/blay09/mods/farmingforblockheads/menu/FakeSlot`
- `net/blay09/mods/farmingforblockheads/menu/MarketBasketSlot`
- `net/blay09/mods/farmingforblockheads/menu/MarketListingSlot`
- `net/blay09/mods/farmingforblockheads/menu/MarketMenu`
- `net/blay09/mods/farmingforblockheads/menu/MarketPaymentSlot`
- `net/blay09/mods/farmingforblockheads/menu/ModMenus`

### items
- `net/blay09/mods/farmingforblockheads/item/FertilizerItem`
- `net/blay09/mods/farmingforblockheads/item/ModItems`

### network
- `net/blay09/mods/farmingforblockheads/network/ChickenNestEffectMessage`
- `net/blay09/mods/farmingforblockheads/network/MarketCategoriesMessage`
- `net/blay09/mods/farmingforblockheads/network/MarketPutInBasketMessage`
- `net/blay09/mods/farmingforblockheads/network/ModNetworking`

### recipes
- `net/blay09/mods/farmingforblockheads/recipe/MarketRecipe`
- `net/blay09/mods/farmingforblockheads/recipe/ModRecipes`

