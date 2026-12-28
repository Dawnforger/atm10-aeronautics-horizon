# Dossier: Mystical Automation (`mysticalautomation`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/MysticalAutomation-1.21.1-1.0.8.jar`
- **SHA-512:** `5f00c98e399b3b99fd5fb1db4e89b4ee48d61d4eeeb9cfe3adb23e58f51e603ad58e884b6dde9c7ff2c8baec82c3a668ad50553a8c421798fb6e1ad10e784189`
- **Size:** 281,634 bytes
- **Loader:** neoforge | **Version:** 1.0.8
- **License:** MIT → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** BlakeBr0
- **URL:** https://blakesmods.com/mystical-automation
- **Dependencies:** cucumber, mysticalagriculture
- **Totals:** 83 classes, 7 blockstates, 7 item models, 42 en_us lang keys

## Description

Adds machines for automating different aspects of Mystical Agriculture!

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/minecraft/`**: `tags`: 1
- **`data/mysticalautomation/`**: `recipe`: 24, `loot_table`: 7, `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/mysticalagriculture/`**: `patchouli_books`: 8
- **`assets/mysticalautomation/`**: `textures`: 23, `models`: 21, `blockstates`: 7, `lang`: 4

## Recipe Types

- `mysticalautomation:farmer`: 17
- `crafting_shaped`: 7

## Top Java Packages

- `com.blakebr0.mysticalautomation.tileentity` (12 classes)
- `com.blakebr0.mysticalautomation.block` (7 classes)
- `com.blakebr0.mysticalautomation.client.screen` (7 classes)
- `com.blakebr0.mysticalautomation.container` (7 classes)
- `com.blakebr0.mysticalautomation.init` (7 classes)
- `com.blakebr0.mysticalautomation.client.screen.widget` (4 classes)
- `com.blakebr0.mysticalautomation.util` (4 classes)
- `com.blakebr0.mysticalautomation.compat` (4 classes)
- `com.blakebr0.mysticalautomation.compat.jei.transfer` (4 classes)
- `com.blakebr0.mysticalautomation.lib` (4 classes)
- `com.blakebr0.mysticalautomation.network.payload` (4 classes)
- `com.blakebr0.mysticalautomation.compat.jei` (3 classes)
- `com.blakebr0.mysticalautomation.api.crafting` (2 classes)
- `com.blakebr0.mysticalautomation.container.slot` (2 classes)
- `com.blakebr0.mysticalautomation.compat.jei.category` (2 classes)
- `com.blakebr0.mysticalautomation.crafting.recipe` (2 classes)
- `com.blakebr0.mysticalautomation.client` (1 classes)
- `com.blakebr0.mysticalautomation.compat.crafttweaker` (1 classes)
- `com.blakebr0.mysticalautomation.compat.jei.recipe` (1 classes)
- `com.blakebr0.mysticalautomation.crafting` (1 classes)

## Key Java Classes (Sample)

### blocks
- `com/blakebr0/mysticalautomation/block/AwakeningAltarnatorBlock`
- `com/blakebr0/mysticalautomation/block/CrafterBlock`
- `com/blakebr0/mysticalautomation/block/EnchanternatorBlock`
- `com/blakebr0/mysticalautomation/block/FarmerBlock`
- `com/blakebr0/mysticalautomation/block/FertilizerBlock`
- `com/blakebr0/mysticalautomation/block/InfuserBlock`
- `com/blakebr0/mysticalautomation/block/InfusionAltarnatorBlock`
- `com/blakebr0/mysticalautomation/init/ModBlocks`

### menus_screens
- `com/blakebr0/mysticalautomation/client/screen/AwakeningAltarnatorScreen`
- `com/blakebr0/mysticalautomation/client/screen/CrafterScreen`
- `com/blakebr0/mysticalautomation/client/screen/EnchanternatorScreen`
- `com/blakebr0/mysticalautomation/client/screen/FarmerScreen`
- `com/blakebr0/mysticalautomation/client/screen/FertilizerScreen`
- `com/blakebr0/mysticalautomation/client/screen/InfuserScreen`
- `com/blakebr0/mysticalautomation/client/screen/InfusionAltarnatorScreen`
- `com/blakebr0/mysticalautomation/client/screen/widget/EnchanternatorLevelWidget`
- `com/blakebr0/mysticalautomation/client/screen/widget/FarmerStageProgressWidget`
- `com/blakebr0/mysticalautomation/client/screen/widget/InfuserProgressWidget`
- `com/blakebr0/mysticalautomation/client/screen/widget/InfuserSelectedWidget`
- `com/blakebr0/mysticalautomation/container/slot/FakeSlot`
- `com/blakebr0/mysticalautomation/container/slot/HiddenSlot`
- `com/blakebr0/mysticalautomation/container/EnchanternatorContainer`
- `com/blakebr0/mysticalautomation/container/FarmerContainer`
- `com/blakebr0/mysticalautomation/container/AwakeningAltarnatorContainer`
- `com/blakebr0/mysticalautomation/container/CrafterContainer`
- `com/blakebr0/mysticalautomation/container/InfusionAltarnatorContainer`
- `com/blakebr0/mysticalautomation/container/FertilizerContainer`
- `com/blakebr0/mysticalautomation/container/InfuserContainer`

### items
- `com/blakebr0/mysticalautomation/init/ModItems`

### recipes
- `com/blakebr0/mysticalautomation/compat/jei/recipe/FertilizerFakeRecipe`
- `com/blakebr0/mysticalautomation/crafting/recipe/FarmerRecipe`

### events
- `com/blakebr0/mysticalautomation/compat/jei/GhostIngredientHandler`
- `com/blakebr0/mysticalautomation/compat/jei/transfer/AwakeningAltarnatorRecipeTransferHandler`
- `com/blakebr0/mysticalautomation/compat/jei/transfer/CrafterRecipeTransferHandler`
- `com/blakebr0/mysticalautomation/compat/jei/transfer/EnchanternatorRecipeTransferHandler`
- `com/blakebr0/mysticalautomation/compat/jei/transfer/InfusionAltarnatorRecipeTransferHandler`
- `com/blakebr0/mysticalautomation/handler/RegisterCapabilityHandler`
- `com/blakebr0/mysticalautomation/network/NetworkHandler`

### config
- `com/blakebr0/mysticalautomation/config/ModConfigs`

### block_entities
- `com/blakebr0/mysticalautomation/tileentity/InfuserTileEntity`
- `com/blakebr0/mysticalautomation/tileentity/CrafterTileEntity`
- `com/blakebr0/mysticalautomation/tileentity/FarmerTileEntity`
- `com/blakebr0/mysticalautomation/tileentity/FertilizerTileEntity`
- `com/blakebr0/mysticalautomation/tileentity/InfusionAltarnatorTileEntity`
- `com/blakebr0/mysticalautomation/tileentity/AwakeningAltarnatorTileEntity`
- `com/blakebr0/mysticalautomation/tileentity/EnchanternatorTileEntity`

### network
- `com/blakebr0/mysticalautomation/network/payload/ReloadIngredientCachePayload`
- `com/blakebr0/mysticalautomation/network/payload/EnchanternatorSelectLevelPayload`
- `com/blakebr0/mysticalautomation/network/payload/SetFakeRecipeSlotPayload`
- `com/blakebr0/mysticalautomation/network/payload/InfuserSelectIndexPayload`
- `com/blakebr0/mysticalautomation/network/NetworkHandler`

