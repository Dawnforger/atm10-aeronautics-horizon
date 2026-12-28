# Dossier: IntegratedScripting (`integratedscripting`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/integratedscripting-1.21.1-neoforge-1.0.27.jar`
- **SHA-512:** `1c13cc2927065ce6b62e169373c2ec877c6e0b82daab6e71c4b0a7f8d1efc1571c9ea93cb212c7f7c1a9dac85b848da86b60637fb0fcb22ce2826917beea10d4`
- **Size:** 29,425,211 bytes
- **Loader:** neoforge | **Version:** 1.0.27
- **License:** MIT → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** rubensworks (aka kroeser)
- **URL:** https://www.curseforge.com/minecraft/mc-mods/integrated-scripting
- **Dependencies:** commoncapabilities, cyclopscore, integrateddynamics
- **Totals:** 108 classes, 3 blockstates, 4 item models, 168 en_us lang keys

## Description

Create scripts for handling operations in Integrated Dynamics.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/integrateddynamics/`**: `tags`: 1
- **`data/integratedscripting/`**: `advancement`: 8, `recipe`: 5, `loot_table`: 2, `info`: 2, `structure`: 1

## Asset Inventory (`assets/`)

- **`assets/integratedscripting/`**: `lang`: 30, `textures`: 14, `models`: 9, `blockstates`: 3
- **`assets/minecraft/`**: `atlases`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 3
- `integrateddynamics:mechanical_drying_basin`: 1
- `integrateddynamics:drying_basin`: 1

## Top Java Packages

- `org.cyclops.integratedscripting.evaluate.translation.translator` (14 classes)
- `org.cyclops.integratedscripting.client.gui.component.input` (8 classes)
- `org.cyclops.integratedscripting.core.network` (8 classes)
- `org.cyclops.integratedscripting.api.network` (8 classes)
- `org.cyclops.integratedscripting.gametest` (7 classes)
- `org.cyclops.integratedscripting` (6 classes)
- `org.cyclops.integratedscripting.inventory.container` (6 classes)
- `org.cyclops.integratedscripting.blockentity` (5 classes)
- `org.cyclops.integratedscripting.api.evaluate.translation` (5 classes)
- `org.cyclops.integratedscripting.evaluate` (4 classes)
- `org.cyclops.integratedscripting.part` (4 classes)
- `org.cyclops.integratedscripting.core.language` (4 classes)
- `org.cyclops.integratedscripting.client.gui.container` (3 classes)
- `org.cyclops.integratedscripting.network.packet` (3 classes)
- `org.cyclops.integratedscripting.core.packageddependencies` (3 classes)
- `org.cyclops.integratedscripting.block` (3 classes)
- `org.cyclops.integratedscripting.evaluate.translation` (2 classes)
- `org.cyclops.integratedscripting.proxy` (2 classes)
- `org.cyclops.integratedscripting.core.evaluate` (2 classes)
- `org.cyclops.integratedscripting.api.language` (2 classes)

## Key Java Classes (Sample)

### menus_screens
- `org/cyclops/integratedscripting/client/gui/image/ScriptImages`
- `org/cyclops/integratedscripting/client/gui/component/input/WidgetDialog`
- `org/cyclops/integratedscripting/client/gui/component/input/TextFieldHelperExtended`
- `org/cyclops/integratedscripting/client/gui/component/input/WidgetTextArea`
- `org/cyclops/integratedscripting/client/gui/container/ContainerScreenScriptingDrive`
- `org/cyclops/integratedscripting/client/gui/container/ContainerScreenTerminalScripting`
- `org/cyclops/integratedscripting/inventory/container/ContainerScriptingDriveConfig`
- `org/cyclops/integratedscripting/inventory/container/ContainerScriptingDrive`
- `org/cyclops/integratedscripting/inventory/container/ContainerTerminalScripting`
- `org/cyclops/integratedscripting/inventory/container/ContainerTerminalScriptingConfig`

### block_entities
- `org/cyclops/integratedscripting/blockentity/BlockEntityScriptingDriveConfig`
- `org/cyclops/integratedscripting/blockentity/BlockEntityScriptingDrive`

### config
- `org/cyclops/integratedscripting/blockentity/BlockEntityScriptingDriveConfig`
- `org/cyclops/integratedscripting/inventory/container/ContainerScriptingDriveConfig`
- `org/cyclops/integratedscripting/inventory/container/ContainerTerminalScriptingConfig`
- `org/cyclops/integratedscripting/GeneralConfig`
- `org/cyclops/integratedscripting/component/DataComponentDiskIdConfig`
- `org/cyclops/integratedscripting/block/BlockScriptingDriveConfig`
- `org/cyclops/integratedscripting/block/BlockMendesiteConfig`
- `org/cyclops/integratedscripting/item/ItemScriptingDiskConfig`

### commands
- `org/cyclops/integratedscripting/command/CommandTestScript`

### network
- `org/cyclops/integratedscripting/network/packet/TerminalScriptingModifiedScriptPacket`
- `org/cyclops/integratedscripting/network/packet/TerminalScriptingCreateNewScriptPacket`
- `org/cyclops/integratedscripting/network/packet/TerminalScriptingDeleteScriptPacket`
- `org/cyclops/integratedscripting/core/network/ScriptingNetworkHelpers`
- `org/cyclops/integratedscripting/core/network/GraalScript`
- `org/cyclops/integratedscripting/core/network/ScriptingData`
- `org/cyclops/integratedscripting/core/network/GraalScriptFactory`
- `org/cyclops/integratedscripting/core/network/ScriptingNetwork`
- `org/cyclops/integratedscripting/core/network/LazyOutputStream`
- `org/cyclops/integratedscripting/core/network/ScriptingDriveNetworkElement`
- `org/cyclops/integratedscripting/api/network/IScriptingNetwork`
- `org/cyclops/integratedscripting/api/network/IScript`
- `org/cyclops/integratedscripting/api/network/IScriptingData`
- `org/cyclops/integratedscripting/api/network/IScriptMember`
- `org/cyclops/integratedscripting/api/network/IScriptFactory`

### events
- `org/cyclops/integratedscripting/core/evaluate/ScriptVariableFacadeHandler`
- `org/cyclops/integratedscripting/core/language/LanguageHandlers`
- `org/cyclops/integratedscripting/core/language/LanguageHandlerRegistry`
- `org/cyclops/integratedscripting/core/language/LanguageHandlerJavaScript`
- `org/cyclops/integratedscripting/api/evaluate/translation/ValueTranslatorRegisterEvent`
- `org/cyclops/integratedscripting/api/language/ILanguageHandler`
- `org/cyclops/integratedscripting/api/language/ILanguageHandlerRegistry`

### items
- `org/cyclops/integratedscripting/core/item/ScriptVariableFacade`
- `org/cyclops/integratedscripting/api/item/IScriptVariableFacade`
- `org/cyclops/integratedscripting/item/ItemScriptingDisk`
- `org/cyclops/integratedscripting/item/ItemScriptingDiskConfig`

### blocks
- `org/cyclops/integratedscripting/block/BlockScriptingDriveConfig`
- `org/cyclops/integratedscripting/block/BlockScriptingDrive`
- `org/cyclops/integratedscripting/block/BlockMendesiteConfig`

