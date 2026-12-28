# Dossier: AE2WTLib (`ae2wtlib`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ae2wtlib-19.5.1.jar`
- **SHA-512:** `0659d755c6ae91551d30c20b948d5bde0a39b2ae9825b1a4e132f0bbd10e032f18d82b6847261360589f36980ed3597ef6c6947b680523a1de767a9b7953682e`
- **Size:** 252,091 bytes
- **Loader:** neoforge | **Version:** 19.5.1
- **License:** MIT → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** mari_023, Ridanisaurus
- **URL:** https://github.com/Mari023/AE2WirelessTerminalLibrary/issues
- **Dependencies:** ae2, ae2wtlib_api, curios, extendedae, megacells
- **Totals:** 85 classes, 0 blockstates, 5 item models, 46 en_us lang keys

## Description

Adds Wireless versions of ae2 Terminals with infinite range capabilities.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/ae2wtlib/`**: `recipe`: 11, `advancement`: 10, `tags`: 1
- **`data/curios/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/ae2/`**: `screens`: 7, `textures`: 3, `ae2guide`: 1
- **`assets/ae2wtlib/`**: `lang`: 13, `ae2guide`: 7, `models`: 5, `textures`: 5

## Recipe Types

- `minecraft:crafting_shaped`: 4
- `ae2wtlib:combine`: 3
- `ae2wtlib:upgrade`: 3
- `minecraft:crafting_shapeless`: 1

## Top Java Packages

- `de.mari_023.ae2wtlib.wct` (17 classes)
- `de.mari_023.ae2wtlib` (12 classes)
- `de.mari_023.ae2wtlib.wct.magnet_card` (10 classes)
- `de.mari_023.ae2wtlib.networking` (9 classes)
- `de.mari_023.ae2wtlib.wut.recipe` (7 classes)
- `de.mari_023.ae2wtlib.mixin` (6 classes)
- `de.mari_023.ae2wtlib.hotkeys` (5 classes)
- `de.mari_023.ae2wtlib.wat` (5 classes)
- `de.mari_023.ae2wtlib.wet` (5 classes)
- `de.mari_023.ae2wtlib.recipeviewer` (4 classes)
- `de.mari_023.ae2wtlib.wut.select` (3 classes)
- `de.mari_023.ae2wtlib.wut` (2 classes)

## Key Java Classes (Sample)

### config
- `de/mari_023/ae2wtlib/AE2wtlibClientConfig`
- `de/mari_023/ae2wtlib/AE2wtlibConfig`

### events
- `de/mari_023/ae2wtlib/AE2wtlibEvents`
- `de/mari_023/ae2wtlib/mixin/AEItemsMixin`
- `de/mari_023/ae2wtlib/mixin/GuiMixin`
- `de/mari_023/ae2wtlib/mixin/MinecraftMixin`
- `de/mari_023/ae2wtlib/mixin/ServerPlayerGameModeMixin`
- `de/mari_023/ae2wtlib/mixin/ServerPlayerMixin`
- `de/mari_023/ae2wtlib/mixin/package-info`
- `de/mari_023/ae2wtlib/wct/CraftingTerminalHandler`
- `de/mari_023/ae2wtlib/wct/magnet_card/MagnetHandler`

### items
- `de/mari_023/ae2wtlib/AE2wtlibItems`

### network
- `de/mari_023/ae2wtlib/networking/AE2wtlibPacket`
- `de/mari_023/ae2wtlib/networking/CycleTerminalPacket`
- `de/mari_023/ae2wtlib/networking/PickBlockPacket`
- `de/mari_023/ae2wtlib/networking/RestockAmountPacket`
- `de/mari_023/ae2wtlib/networking/SelectTerminalPacket`
- `de/mari_023/ae2wtlib/networking/TerminalSettingsPacket`
- `de/mari_023/ae2wtlib/networking/UpdateRestockPacket`

### recipes
- `de/mari_023/ae2wtlib/wut/recipe/Combine`
- `de/mari_023/ae2wtlib/wut/recipe/CombineSerializer`
- `de/mari_023/ae2wtlib/wut/recipe/Common`
- `de/mari_023/ae2wtlib/wut/recipe/InputHelper`
- `de/mari_023/ae2wtlib/wut/recipe/Upgrade`
- `de/mari_023/ae2wtlib/wut/recipe/UpgradeSerializer`
- `de/mari_023/ae2wtlib/wut/recipe/package-info`

## Nested JarJar Modules

- `META-INF/jarjar/de.mari_023.ae2wtlib_api-19.5.1.jar` — `ae2wtlib_api` (40 classes, license: MIT)

