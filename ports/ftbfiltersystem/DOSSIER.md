# Dossier: FTB Filter System (`ftbfiltersystem`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ftb-filter-system-neoforge-21.1.4.jar`
- **SHA-512:** `7c0228b58f7085a3af929052f6baf93a6a29f2c39c51525630745b34d1c5b12fe8364184ad2ba06b7ecd2225e8ee3b577269f6ee0e5266f8e338756f78cce076`
- **Size:** 211,671 bytes
- **Loader:** neoforge | **Version:** 21.1.4
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** FTB Team
- **URL:** https://www.curseforge.com/minecraft/mc-mods/ftb-filter-system
- **Dependencies:** architectury, ftblibrary, ftbxmodcompat, jei
- **Totals:** 99 classes, 0 blockstates, 1 item models, 65 en_us lang keys

## Description

Smart and highly configurable item filtering system with useful GUI configuration

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/ftbfiltersystem/`**: `recipe`: 1

## Asset Inventory (`assets/`)

- **`assets/ftbfiltersystem/`**: `textures`: 6, `lang`: 4, `models`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 1

## Top Java Packages

- `dev.ftb.mods.ftbfiltersystem.client.gui` (25 classes)
- `dev.ftb.mods.ftbfiltersystem.filter` (11 classes)
- `dev.ftb.mods.ftbfiltersystem.api.filter` (8 classes)
- `dev.ftb.mods.ftbfiltersystem.api` (7 classes)
- `dev.ftb.mods.ftbfiltersystem.util` (6 classes)
- `dev.ftb.mods.ftbfiltersystem.filter.compound` (5 classes)
- `dev.ftb.mods.ftbfiltersystem.integration.jei` (5 classes)
- `dev.ftb.mods.ftbfiltersystem.client` (4 classes)
- `dev.ftb.mods.ftbfiltersystem.client.gui.widget` (4 classes)
- `dev.ftb.mods.ftbfiltersystem.registry` (4 classes)
- `dev.ftb.mods.ftbfiltersystem` (3 classes)
- `dev.ftb.mods.ftbfiltersystem.api.client` (3 classes)
- `dev.ftb.mods.ftbfiltersystem.api.client.gui` (3 classes)
- `dev.ftb.mods.ftbfiltersystem.network` (3 classes)
- `dev.ftb.mods.ftbfiltersystem.api.event` (2 classes)
- `architectury_inject_FTBFilterSystem121_common_68cfb66ee56442ffb7c4f9f0b64226e2_4febfdcc118a4cb683d4ac73623201b7208fee2f330e9ec5b17726fd247ca809ftbfiltersystem2114devjar` (1 classes)
- `dev.ftb.mods.ftbfiltersystem.api.client.gui.widget` (1 classes)
- `dev.ftb.mods.ftbfiltersystem.api.event.client` (1 classes)
- `dev.ftb.mods.ftbfiltersystem.neoforge` (1 classes)
- `dev.ftb.mods.ftbfiltersystem.registry.item` (1 classes)

## Key Java Classes (Sample)

### commands
- `dev/ftb/mods/ftbfiltersystem/FilterSystemCommands`

### menus_screens
- `dev/ftb/mods/ftbfiltersystem/api/client/gui/AbstractComparisonConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/api/client/gui/AbstractFilterConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/api/client/gui/AbstractFilterScreen`
- `dev/ftb/mods/ftbfiltersystem/api/client/gui/widget/CustomCheckbox`
- `dev/ftb/mods/ftbfiltersystem/client/gui/AbstractItemEditorConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/ComponentConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/CustomConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/DurabilityConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/ExpressionConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/FilterScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/FoodValueConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/GhostDropReceiver`
- `dev/ftb/mods/ftbfiltersystem/client/gui/ItemConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/ItemTagConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/MaxCountConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/ModConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/StackSizeConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/widget/CustomSelectionList`
- `dev/ftb/mods/ftbfiltersystem/client/gui/widget/CustomStringWidget`
- `dev/ftb/mods/ftbfiltersystem/client/gui/widget/ItemWidget`

### config
- `dev/ftb/mods/ftbfiltersystem/api/client/gui/AbstractComparisonConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/api/client/gui/AbstractFilterConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/AbstractItemEditorConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/ComponentConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/CustomConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/DurabilityConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/ExpressionConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/FoodValueConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/ItemConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/ItemTagConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/MaxCountConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/ModConfigScreen`
- `dev/ftb/mods/ftbfiltersystem/client/gui/StackSizeConfigScreen`

### events
- `dev/ftb/mods/ftbfiltersystem/api/event/CustomFilterEvent`
- `dev/ftb/mods/ftbfiltersystem/api/event/FilterRegistrationEvent`
- `dev/ftb/mods/ftbfiltersystem/api/event/client/ClientFilterRegistrationEvent`
- `dev/ftb/mods/ftbfiltersystem/integration/jei/FFSGhostHandler`
- `dev/ftb/mods/ftbfiltersystem/integration/jei/FFSScreenHandler`

### network
- `dev/ftb/mods/ftbfiltersystem/network/FTBFilterSystemNet`
- `dev/ftb/mods/ftbfiltersystem/network/SyncFilterMessage`

### items
- `dev/ftb/mods/ftbfiltersystem/registry/ModItems`
- `dev/ftb/mods/ftbfiltersystem/registry/item/SmartFilterItem`

