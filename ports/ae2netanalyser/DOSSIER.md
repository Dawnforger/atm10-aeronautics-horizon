# Dossier: AE2NetworkAnalyzer (`ae2netanalyser`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/AE2NetworkAnalyzer-1.21-2.1.5-neoforge.jar`
- **SHA-512:** `49fce362c9874952fc2c8259573f4ac00a075571786a41374f947408d19caa09bdb817ef5302f4b453b06498f603cd9e153c1589a50043945b4614c5665862e1`
- **Size:** 1,686,091 bytes
- **Loader:** neoforge | **Version:** 1.21-2.1.5-neoforge
- **License:** LGPL-3.0 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** GlodBlock
- **URL:** https://github.com/GlodBlock/ExtendedAE
- **Dependencies:** ae2, glodium
- **Totals:** 57 classes, 0 blockstates, 2 item models, 38 en_us lang keys

## Description

Add a tool to analyze your AE network easily.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/ae2netanalyser/`**: `advancement`: 1, `recipe`: 1

## Asset Inventory (`assets/`)

- **`assets/ae2/`**: `screens`: 2, `textures`: 2
- **`assets/ae2netanalyser/`**: `ae2guide`: 7, `lang`: 6, `textures`: 3, `models`: 2

## Recipe Types

- `minecraft:crafting_shaped`: 1

## Top Java Packages

- `com.glodblock.github.ae2netanalyser.network.packets` (9 classes)
- `com.glodblock.github.ae2netanalyser.common.me.ticker` (6 classes)
- `com.glodblock.github.ae2netanalyser.common.items` (5 classes)
- `com.glodblock.github.ae2netanalyser.client.gui.elements` (4 classes)
- `com.glodblock.github.ae2netanalyser.client.render` (4 classes)
- `com.glodblock.github.ae2netanalyser.common.me` (4 classes)
- `com.glodblock.github.ae2netanalyser.common.me.netdata` (4 classes)
- `com.glodblock.github.ae2netanalyser.client.gui.buttons` (3 classes)
- `com.glodblock.github.ae2netanalyser.client.gui` (3 classes)
- `com.glodblock.github.ae2netanalyser.common` (2 classes)
- `com.glodblock.github.ae2netanalyser.common.me.tracker` (2 classes)
- `com.glodblock.github.ae2netanalyser.container` (2 classes)
- `com.glodblock.github.ae2netanalyser.datagen` (2 classes)
- `com.glodblock.github.ae2netanalyser.util` (2 classes)
- `com.glodblock.github.ae2netanalyser` (1 classes)
- `com.glodblock.github.ae2netanalyser.client.gui.textures` (1 classes)
- `com.glodblock.github.ae2netanalyser.common.inventory` (1 classes)
- `com.glodblock.github.ae2netanalyser.mixins` (1 classes)
- `com.glodblock.github.ae2netanalyser.network` (1 classes)

## Key Java Classes (Sample)

### menus_screens
- `com/glodblock/github/ae2netanalyser/client/gui/buttons/BaseButton`
- `com/glodblock/github/ae2netanalyser/client/gui/buttons/CycleButton`
- `com/glodblock/github/ae2netanalyser/client/gui/buttons/NameTooltip`
- `com/glodblock/github/ae2netanalyser/client/gui/elements/ClickableArea`
- `com/glodblock/github/ae2netanalyser/client/gui/elements/ColorArea`
- `com/glodblock/github/ae2netanalyser/client/gui/elements/DraggableArea`
- `com/glodblock/github/ae2netanalyser/client/gui/elements/DrawableArea`
- `com/glodblock/github/ae2netanalyser/client/gui/GuiAnalyser`
- `com/glodblock/github/ae2netanalyser/client/gui/GuiProfiler`
- `com/glodblock/github/ae2netanalyser/client/gui/textures/Blitters`
- `com/glodblock/github/ae2netanalyser/container/ContainerAnalyser`
- `com/glodblock/github/ae2netanalyser/container/ContainerProfiler`

### events
- `com/glodblock/github/ae2netanalyser/client/render/NetworkDataHandler`
- `com/glodblock/github/ae2netanalyser/client/render/ProfileDataHandler`
- `com/glodblock/github/ae2netanalyser/common/AEARegistryHandler`
- `com/glodblock/github/ae2netanalyser/mixins/MixinTickManagerService`
- `com/glodblock/github/ae2netanalyser/network/AEANetworkHandler`

### config
- `com/glodblock/github/ae2netanalyser/network/packets/CAnalyserConfigSave`
- `com/glodblock/github/ae2netanalyser/network/packets/CTickConfigSave`
- `com/glodblock/github/ae2netanalyser/network/packets/SAnalyserConfigInit`
- `com/glodblock/github/ae2netanalyser/network/packets/STickConfigInit`

### network
- `com/glodblock/github/ae2netanalyser/network/AEANetworkHandler`
- `com/glodblock/github/ae2netanalyser/network/packets/CAnalyserConfigSave`
- `com/glodblock/github/ae2netanalyser/network/packets/CAnalyserGeneric`
- `com/glodblock/github/ae2netanalyser/network/packets/CTickConfigSave`
- `com/glodblock/github/ae2netanalyser/network/packets/CTickProfilerRequest`
- `com/glodblock/github/ae2netanalyser/network/packets/SAnalyserConfigInit`
- `com/glodblock/github/ae2netanalyser/network/packets/SNetworkDataUpdate`
- `com/glodblock/github/ae2netanalyser/network/packets/SProfileDataUpdate`
- `com/glodblock/github/ae2netanalyser/network/packets/STickConfigInit`

