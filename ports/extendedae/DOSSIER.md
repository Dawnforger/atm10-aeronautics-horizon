# Dossier: ExtendedAE (`extendedae`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ExtendedAE-1.21-2.2.35-neoforge.jar`
- **SHA-512:** `e5b76a50802087d999bf6c113bc635e8ade9f20e06f4d3276a144f4eaa3090fc3b6c67b9b6a1f7d0d036e48e69f601114a0cc92c5a8d45953f895718f806348c`
- **Size:** 5,578,031 bytes
- **Loader:** neoforge | **Version:** 1.21-2.2.35-neoforge
- **License:** LGPL-3.0 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** GlodBlock
- **URL:** https://github.com/GlodBlock/ExtendedAE
- **Dependencies:** ae2, ae2wtlib, ae2wtlib_api, glodium, guideme
- **Totals:** 426 classes, 35 blockstates, 80 item models, 253 en_us lang keys

## Description

Add some QoL extended contents for AE2

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/ae2/`**: `tags`: 2
- **`data/c/`**: `tags`: 16
- **`data/curios/`**: `tags`: 1
- **`data/extendedae/`**: `recipe`: 117, `advancement`: 52, `loot_table`: 35, `tags`: 4
- **`data/minecraft/`**: `tags`: 4

## Asset Inventory (`assets/`)

- **`assets/ae2/`**: `screens`: 38, `textures`: 30
- **`assets/extendedae/`**: `ae2guide`: 498, `models`: 183, `textures`: 170, `blockstates`: 35, `lang`: 12

## Recipe Types

- `extendedae:crystal_assembler`: 39
- `minecraft:crafting_shaped`: 27
- `minecraft:crafting_shapeless`: 23
- `extendedae:circuit_cutter`: 9
- `extendedae:crystal_fixer`: 6
- `ae2:inscriber`: 3
- `ae2wtlib:combine`: 3
- `ae2:transform`: 2
- `minecraft:blasting`: 1
- `mekanism:crushing`: 1
- `mekanism:enriching`: 1
- `minecraft:smelting`: 1
- `ae2wtlib:upgrade`: 1

## Top Java Packages

- `com.glodblock.github.extendedae.client.gui` (43 classes)
- `com.glodblock.github.extendedae.container` (34 classes)
- `com.glodblock.github.extendedae.common.parts` (24 classes)
- `com.glodblock.github.extendedae.common.blocks` (22 classes)
- `com.glodblock.github.extendedae.common.tileentities` (22 classes)
- `com.glodblock.github.extendedae.common.items` (18 classes)
- `com.glodblock.github.extendedae.client.model` (12 classes)
- `com.glodblock.github.extendedae.common.me` (12 classes)
- `com.glodblock.github.extendedae.util` (12 classes)
- `com.glodblock.github.extendedae.mixins` (11 classes)
- `com.glodblock.github.extendedae.common.tileentities.matrix` (10 classes)
- `com.glodblock.github.extendedae.client.button` (9 classes)
- `com.glodblock.github.extendedae.client.gui.widget` (9 classes)
- `com.glodblock.github.extendedae.client.render.tesr` (9 classes)
- `com.glodblock.github.extendedae.common.me.taglist` (9 classes)
- `com.glodblock.github.extendedae.recipe` (9 classes)
- `com.glodblock.github.extendedae.api` (8 classes)
- `com.glodblock.github.extendedae.common.blocks.matrix` (8 classes)
- `com.glodblock.github.extendedae.container.pattern` (8 classes)
- `com.glodblock.github.extendedae.datagen` (7 classes)

## Key Java Classes (Sample)

### events
- `com/glodblock/github/extendedae/client/ClientRegistryHandler`
- `com/glodblock/github/extendedae/client/render/EAEHighlightHandler`
- `com/glodblock/github/extendedae/common/EAERegistryHandler`
- `com/glodblock/github/extendedae/container/pattern/PatternGuiHandler`
- `com/glodblock/github/extendedae/mixins/MixinAbstractContainerScreen`
- `com/glodblock/github/extendedae/mixins/MixinAbstractLevelEmitterPart`
- `com/glodblock/github/extendedae/mixins/MixinAEBasePart`
- `com/glodblock/github/extendedae/mixins/MixinAECraftingPattern`
- `com/glodblock/github/extendedae/mixins/MixinAppEngInternalInventory`
- `com/glodblock/github/extendedae/mixins/MixinClearPatternAccessTerminalPacket`
- `com/glodblock/github/extendedae/mixins/MixinEnderSavedData`
- `com/glodblock/github/extendedae/mixins/MixinPatternAccessTerminalPacket`
- `com/glodblock/github/extendedae/mixins/MixinPatternAccessTermMenu`
- `com/glodblock/github/extendedae/mixins/MixinRenderBlockOutlineHook`
- `com/glodblock/github/extendedae/mixins/MixinScreen`
- `com/glodblock/github/extendedae/network/EAENetworkHandler`

### menus_screens
- `com/glodblock/github/extendedae/client/gui/GuiActiveFormationPlane`
- `com/glodblock/github/extendedae/client/gui/GuiAssemblerMatrix`
- `com/glodblock/github/extendedae/client/gui/GuiCaner`
- `com/glodblock/github/extendedae/client/gui/GuiCircuitCutter`
- `com/glodblock/github/extendedae/client/gui/GuiConfigModifier`
- `com/glodblock/github/extendedae/client/gui/GuiCrystalAssembler`
- `com/glodblock/github/extendedae/client/gui/GuiExDrive`
- `com/glodblock/github/extendedae/client/gui/GuiExInscriber`
- `com/glodblock/github/extendedae/client/gui/GuiExInterface`
- `com/glodblock/github/extendedae/client/gui/GuiExIOBus`
- `com/glodblock/github/extendedae/client/gui/GuiExIOPort`
- `com/glodblock/github/extendedae/client/gui/GuiExMolecularAssembler`
- `com/glodblock/github/extendedae/client/gui/GuiExPatternProvider`
- `com/glodblock/github/extendedae/client/gui/GuiExPatternTerminal`
- `com/glodblock/github/extendedae/client/gui/GuiIngredientBuffer`
- `com/glodblock/github/extendedae/client/gui/GuiModExportBus`
- `com/glodblock/github/extendedae/client/gui/GuiModStorageBus`
- `com/glodblock/github/extendedae/client/gui/GuiPatternModifier`
- `com/glodblock/github/extendedae/client/gui/GuiPreciseExportBus`
- `com/glodblock/github/extendedae/client/gui/GuiPreciseStorageBus`
- `com/glodblock/github/extendedae/client/gui/GuiRenamer`
- `com/glodblock/github/extendedae/client/gui/GuiSmartAnnihilationPlane`
- `com/glodblock/github/extendedae/client/gui/GuiTagExportBus`
- `com/glodblock/github/extendedae/client/gui/GuiTagStorageBus`
- `com/glodblock/github/extendedae/client/gui/GuiThresholdExportBus`

### config
- `com/glodblock/github/extendedae/client/gui/GuiConfigModifier`
- `com/glodblock/github/extendedae/client/gui/subgui/OutputSideConfig`
- `com/glodblock/github/extendedae/common/inventory/OversizeConfigInv`
- `com/glodblock/github/extendedae/common/items/tools/ItemConfigModifier`
- `com/glodblock/github/extendedae/common/me/itemhost/HostConfigModifier`
- `com/glodblock/github/extendedae/config/ConfigCondition`
- `com/glodblock/github/extendedae/config/EAEConfig`
- `com/glodblock/github/extendedae/container/ContainerConfigModifier`

### block_entities

### network
- `com/glodblock/github/extendedae/mixins/MixinClearPatternAccessTerminalPacket`
- `com/glodblock/github/extendedae/mixins/MixinPatternAccessTerminalPacket`
- `com/glodblock/github/extendedae/network/EAENetworkHandler`
- `com/glodblock/github/extendedae/network/packet/CEAEGenericPacket`
- `com/glodblock/github/extendedae/network/packet/CPatternKey`
- `com/glodblock/github/extendedae/network/packet/CUpdatePage`
- `com/glodblock/github/extendedae/network/packet/SAssemblerAnimation`
- `com/glodblock/github/extendedae/network/packet/SAssemblerMatrixUpdate`
- `com/glodblock/github/extendedae/network/packet/SEAEGenericPacket`
- `com/glodblock/github/extendedae/network/packet/SExPatternInfo`

### recipes
- `com/glodblock/github/extendedae/recipe/CircuitCutterRecipe`
- `com/glodblock/github/extendedae/recipe/CircuitCutterRecipeBuilder`
- `com/glodblock/github/extendedae/recipe/CircuitCutterRecipeSerializer`
- `com/glodblock/github/extendedae/recipe/CrystalAssemblerRecipe`
- `com/glodblock/github/extendedae/recipe/CrystalAssemblerRecipeBuilder`
- `com/glodblock/github/extendedae/recipe/CrystalAssemblerRecipeSerializer`
- `com/glodblock/github/extendedae/recipe/CrystalFixerRecipe`
- `com/glodblock/github/extendedae/recipe/CrystalFixerRecipeBuilder`
- `com/glodblock/github/extendedae/recipe/CrystalFixerRecipeSerializer`
- `com/glodblock/github/extendedae/xmod/jei/recipe/CircuitCutterCategory`
- `com/glodblock/github/extendedae/xmod/jei/recipe/CrystalAssemblerCategory`
- `com/glodblock/github/extendedae/xmod/jei/recipe/CrystalFixerCategory`
- `com/glodblock/github/extendedae/xmod/jei/recipe/EAERecipeCategory`
- `com/glodblock/github/extendedae/xmod/jei/recipe/JEIStackUtil`

## Nested JarJar Modules

- `META-INF/jarjar/ae2wtlib_api-19.2.0.jar` — `ae2wtlib_api` (38 classes, license: MIT)

