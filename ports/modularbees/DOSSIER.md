# Dossier: ModularBees (`modularbees`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ModularBees-1.21.1-3.4-neoforge.jar`
- **SHA-512:** `5b51faf4262a4054921036f9f580bc80c9030d95fa004144477f5db80bed30323513fd4e59e101e0abe4f592bdc9d7ecab7869b1134ee05e289f76dc38dc124f`
- **Size:** 575,830 bytes
- **Loader:** neoforge | **Version:** 1.21.1-3.4-neoforge
- **License:** LGPL-3.0 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** GlodBlock
- **URL:** -
- **Dependencies:** glodium, kubejs, productivebees
- **Totals:** 222 classes, 1 blockstates, 2 item models, 59 en_us lang keys

## Description

Multiblock beehive for ProductiveBees

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 1
- **`data/industrialforegoingsouls/`**: `tags`: 1
- **`data/justdirethings/`**: `tags`: 1
- **`data/minecraft/`**: `tags`: 2
- **`data/modularbees/`**: `recipe`: 45, `advancement`: 30, `kubejs`: 2, `patchouli_books`: 1
- **`data/tiab/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/modularbees/`**: `textures`: 56, `patchouli_books`: 51, `models`: 24, `lang`: 5, `blockstates`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 21
- `minecraft:crafting_shapeless`: 9
- `modularbees:treater_food`: 8
- `modularbees:overclocker_electrode`: 4
- `productivebees:bottler`: 1
- `productivebees:centrifuge`: 1
- `minecraft:smithing_transform`: 1

## Top Java Packages

- `com.glodblock.github.modularbees.util` (34 classes)
- `com.glodblock.github.modularbees.client.gui` (13 classes)
- `com.glodblock.github.modularbees.common.inventory` (12 classes)
- `com.glodblock.github.modularbees.common.tileentities.hive` (12 classes)
- `com.glodblock.github.modularbees.container` (11 classes)
- `com.glodblock.github.modularbees.common.blocks.hive` (10 classes)
- `com.glodblock.github.modularbees.client.util` (8 classes)
- `com.glodblock.github.modularbees.common.blocks.centrifuge` (8 classes)
- `com.glodblock.github.modularbees.common.tileentities.centrifuge` (8 classes)
- `com.glodblock.github.modularbees.container.base` (8 classes)
- `com.glodblock.github.modularbees.client.gui.elements` (7 classes)
- `com.glodblock.github.modularbees.client.model` (7 classes)
- `com.glodblock.github.modularbees.common.recipe` (6 classes)
- `com.glodblock.github.modularbees.jei` (6 classes)
- `com.glodblock.github.modularbees.mixins` (6 classes)
- `com.glodblock.github.modularbees.xmod.ae.tileentities` (6 classes)
- `com.glodblock.github.modularbees.common.tileentities.base` (5 classes)
- `com.glodblock.github.modularbees.dynamic` (5 classes)
- `com.glodblock.github.modularbees.network` (5 classes)
- `com.glodblock.github.modularbees.common.blocks.base` (4 classes)

## Key Java Classes (Sample)

### menus_screens
- `com/glodblock/github/modularbees/client/gui/elements/BeeDisplay`
- `com/glodblock/github/modularbees/client/gui/elements/EnergyDisplay`
- `com/glodblock/github/modularbees/client/gui/elements/FluidTankDisplay`
- `com/glodblock/github/modularbees/client/gui/elements/IconButton`
- `com/glodblock/github/modularbees/client/gui/elements/ProcessDisplay`
- `com/glodblock/github/modularbees/client/gui/MBAlvearyGui`
- `com/glodblock/github/modularbees/client/gui/MBBaseGui`
- `com/glodblock/github/modularbees/client/gui/MBBeeExtractorGui`
- `com/glodblock/github/modularbees/client/gui/MBDragonGui`
- `com/glodblock/github/modularbees/client/gui/MBFeederGui`
- `com/glodblock/github/modularbees/client/gui/MBGearboxGui`
- `com/glodblock/github/modularbees/client/gui/MBHeaterGui`
- `com/glodblock/github/modularbees/client/gui/MBImportGui`
- `com/glodblock/github/modularbees/client/gui/MBModularBeehiveGui`
- `com/glodblock/github/modularbees/client/gui/MBModularCentrifugeGui`
- `com/glodblock/github/modularbees/client/gui/MBOverclockerGui`
- `com/glodblock/github/modularbees/client/gui/MBTreaterGui`
- `com/glodblock/github/modularbees/container/base/ContainerMBBase`
- `com/glodblock/github/modularbees/container/base/ContainerMBMachine`
- `com/glodblock/github/modularbees/container/base/MBGuiHandler`
- `com/glodblock/github/modularbees/container/ContainerMBAlveary`
- `com/glodblock/github/modularbees/container/ContainerMBBeeExtractor`
- `com/glodblock/github/modularbees/container/ContainerMBDragon`
- `com/glodblock/github/modularbees/container/ContainerMBFeeder`
- `com/glodblock/github/modularbees/container/ContainerMBGearbox`

### events
- `com/glodblock/github/modularbees/client/MBClientRegistryHandler`
- `com/glodblock/github/modularbees/common/caps/EnergyHandlerHost`
- `com/glodblock/github/modularbees/common/caps/FluidHandlerHost`
- `com/glodblock/github/modularbees/common/caps/ItemHandlerHost`
- `com/glodblock/github/modularbees/common/MBRegistryHandler`
- `com/glodblock/github/modularbees/container/base/MBGuiHandler`
- `com/glodblock/github/modularbees/jei/GhostSlotHandler`
- `com/glodblock/github/modularbees/mixins/AbstractContainerScreenMixin`
- `com/glodblock/github/modularbees/mixins/BeeDataMixin`
- `com/glodblock/github/modularbees/mixins/ItemBlockCardboardBoxMixin`
- `com/glodblock/github/modularbees/mixins/MBMixinConfig`
- `com/glodblock/github/modularbees/mixins/ModelManagerMixin`
- `com/glodblock/github/modularbees/mixins/NeoForgeClientXplatImplMixin`
- `com/glodblock/github/modularbees/network/MBNetworkHandler`

### config
- `com/glodblock/github/modularbees/common/MBConfig`
- `com/glodblock/github/modularbees/mixins/MBMixinConfig`

### recipes
- `com/glodblock/github/modularbees/common/recipe/ElectrodeRecipe`
- `com/glodblock/github/modularbees/common/recipe/TreaterRecipe`

### network
- `com/glodblock/github/modularbees/network/CMBGenericPacket`
- `com/glodblock/github/modularbees/network/MBNetworkHandler`
- `com/glodblock/github/modularbees/network/SMBFieldAutoUpdate`
- `com/glodblock/github/modularbees/network/SMBGenericPacket`
- `com/glodblock/github/modularbees/network/SMBHighlighter`

### blocks
- `com/glodblock/github/modularbees/util/RotorBlocks`

