# Dossier: Expanded AE (`expandedae`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/expandedae-2.1.1.jar`
- **SHA-512:** `5d6b0c7430d6f1f2bdb2cb38832ee27d0b28402d16171a9fe746d0275ba54c288405b64b9ad269c010aadd729e82ddeb61b9550c0361c6e1ece2c0bdc77a4b23`
- **Size:** 496,713 bytes
- **Loader:** neoforge | **Version:** 2.1.1
- **License:** GNU Lesser General Public License v3.0 → **Policy:** `ARR_USE_JAR`
- **Authors:** Kolja
- **URL:** -
- **Dependencies:** ae2, ae2wtlib_api, architectury, curios, extendedae, megacells
- **Totals:** 120 classes, 23 blockstates, 30 item models, 69 en_us lang keys

## Description

Adds old QoL features and many random things

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/expandedae/`**: `recipe`: 41, `advancement`: 34, `loot_table`: 23

## Asset Inventory (`assets/`)

- **`assets/ae2/`**: `screens`: 6, `textures`: 2
- **`assets/expandedae/`**: `textures`: 88, `models`: 79, `ae2guide`: 29, `blockstates`: 23, `lang`: 4

## Recipe Types

- `minecraft:crafting_shapeless`: 23
- `minecraft:crafting_shaped`: 12
- `ae2wtlib:combine`: 5
- `ae2wtlib:upgrade`: 1

## Top Java Packages

- `lu.kolja.expandedae.definition` (16 classes)
- `lu.kolja.expandedae.helper.pattern` (8 classes)
- `lu.kolja.expandedae.client.gui.widgets` (6 classes)
- `lu.kolja.expandedae.datagen` (6 classes)
- `lu.kolja.expandedae.mixin.accessor` (6 classes)
- `lu.kolja.expandedae.mixin.patternprovider` (6 classes)
- `lu.kolja.expandedae.client.render` (5 classes)
- `lu.kolja.expandedae.helper.misc` (5 classes)
- `lu.kolja.expandedae.mixin.compat.appflux` (5 classes)
- `lu.kolja.expandedae.mixin.cpu` (4 classes)
- `lu.kolja.expandedae.terminal.wtlib` (4 classes)
- `lu.kolja.expandedae.block.block` (3 classes)
- `lu.kolja.expandedae.block.entity` (3 classes)
- `lu.kolja.expandedae.client.button` (3 classes)
- `lu.kolja.expandedae.enums` (3 classes)
- `lu.kolja.expandedae.item.misc` (3 classes)
- `lu.kolja.expandedae.mixin.compat.advancedae` (3 classes)
- `lu.kolja.expandedae.mixin.misc` (3 classes)
- `lu.kolja.expandedae.terminal` (3 classes)
- `lu.kolja.expandedae.client.util` (2 classes)

## Key Java Classes (Sample)

### blocks
- `lu/kolja/expandedae/block/block/ColorableDriveBlock`
- `lu/kolja/expandedae/block/block/ExpIOPortBlock`
- `lu/kolja/expandedae/block/block/ExpPatternProviderBlock`
- `lu/kolja/expandedae/block/entity/ColorableDriveBlockEntity`
- `lu/kolja/expandedae/block/entity/ExpIOPortBlockEntity`
- `lu/kolja/expandedae/block/entity/ExpPatternProviderBlockEntity`
- `lu/kolja/expandedae/block/ExpBlockBaseScreen`
- `lu/kolja/expandedae/definition/ExpBlocks`

### block_entities
- `lu/kolja/expandedae/block/entity/ColorableDriveBlockEntity`
- `lu/kolja/expandedae/block/entity/ExpIOPortBlockEntity`
- `lu/kolja/expandedae/block/entity/ExpPatternProviderBlockEntity`
- `lu/kolja/expandedae/mixin/accessor/AccessorIOPortBlockEntity`

### entities
- `lu/kolja/expandedae/block/entity/ColorableDriveBlockEntity`
- `lu/kolja/expandedae/block/entity/ExpIOPortBlockEntity`
- `lu/kolja/expandedae/block/entity/ExpPatternProviderBlockEntity`

### menus_screens
- `lu/kolja/expandedae/client/gui/widgets/ExpActionButton`
- `lu/kolja/expandedae/client/gui/widgets/ExpActionItems`
- `lu/kolja/expandedae/client/gui/widgets/ExpIcon`
- `lu/kolja/expandedae/client/gui/widgets/ExpIconButton`
- `lu/kolja/expandedae/client/gui/widgets/ModifyIconButton`
- `lu/kolja/expandedae/menu/ExpPatternProviderMenu`
- `lu/kolja/expandedae/screen/ExpIOPortScreen`

### items
- `lu/kolja/expandedae/client/gui/widgets/ExpActionItems`
- `lu/kolja/expandedae/definition/ExpItems`
- `lu/kolja/expandedae/item/abstracts/UpgradeItem`
- `lu/kolja/expandedae/item/dummy/DummyIntegrationItem`
- `lu/kolja/expandedae/item/misc/ExpCPUItem`
- `lu/kolja/expandedae/item/misc/ExpPatternProviderUpgradeItem`
- `lu/kolja/expandedae/item/misc/ExtPatternProviderUpgradeItem`
- `lu/kolja/expandedae/item/part/ExpEncodingTerminalPartItem`
- `lu/kolja/expandedae/item/part/ExpPatternProviderPartItem`

### events
- `lu/kolja/expandedae/client/render/ExpHighlightHandler`
- `lu/kolja/expandedae/mixin/accessor/AccessorBuiltInModelHooks`
- `lu/kolja/expandedae/mixin/accessor/AccessorCraftingCpuLogic`
- `lu/kolja/expandedae/mixin/accessor/AccessorExecutingCraftingJob`
- `lu/kolja/expandedae/mixin/accessor/AccessorIOPortBlockEntity`
- `lu/kolja/expandedae/mixin/accessor/AccessorPatternEncodingTermMenu`
- `lu/kolja/expandedae/mixin/compat/advancedae/AAEAccessorAdvCraftingCPULogic`
- `lu/kolja/expandedae/mixin/compat/advancedae/AAEAccessorExecutingCraftingJob`
- `lu/kolja/expandedae/mixin/compat/appflux/AppFluxMixinPatternProviderLogic`
- `lu/kolja/expandedae/mixin/compat/appflux/AppFluxMixinPatternProviderMenu`
- `lu/kolja/expandedae/mixin/compat/appflux/AppFluxMixinPatternProviderScreen`
- `lu/kolja/expandedae/mixin/compat/jei/MixinJEIPlugin`
- `lu/kolja/expandedae/mixin/cpu/MixinCPUSelectionList`
- `lu/kolja/expandedae/mixin/cpu/MixinCraftConfirmScreen`
- `lu/kolja/expandedae/mixin/cpu/MixinCraftingCPUCluster`
- `lu/kolja/expandedae/mixin/cpu/MixinModelBakery`
- `lu/kolja/expandedae/mixin/misc/MixinControllerValidator`
- `lu/kolja/expandedae/mixin/misc/MixinSettings`
- `lu/kolja/expandedae/mixin/misc/MixinSettingToggleButton`
- `lu/kolja/expandedae/mixin/MixinPlugin`
- `lu/kolja/expandedae/mixin/patternprovider/MixinPatternProviderLogic`
- `lu/kolja/expandedae/mixin/patternprovider/MixinPatternProviderLogicHost`
- `lu/kolja/expandedae/mixin/patternprovider/MixinPatternProviderMenu`
- `lu/kolja/expandedae/mixin/patternprovider/MixinPatternProviderScreen`
- `lu/kolja/expandedae/mixin/terminal/MixinProcessingEncodingPanel`

### config
- `lu/kolja/expandedae/ExpConfig`

## Nested JarJar Modules

- `META-INF/jarjar/ae2wtlib_api-19.2.3.jar` — `ae2wtlib_api` (38 classes, license: MIT)

