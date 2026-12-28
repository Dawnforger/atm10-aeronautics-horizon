# Dossier: AE2 Import Export Card (`ae2importexportcard`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ae2importexportcard-1.21.1-1.9.1.jar`
- **SHA-512:** `1129b0ae543a19d1bfee1ed589ab8603ff0435077e7c2566585edb71e2cd4775e908cb5ec0736c73888ddffc7984a9eddb691ce6edbf1da4756d56bd7cb0f728`
- **Size:** 688,670 bytes
- **Loader:** neoforge | **Version:** 1.21.1-1.9.1
- **License:** MIT → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Ultramega
- **URL:** https://www.curseforge.com/minecraft/mc-mods/ae2-import-export-card
- **Dependencies:** ae2, ae2wtlib, curios
- **Totals:** 45 classes, 0 blockstates, 3 item models, 8 en_us lang keys

## Description

This mod adds an import, export and block picker card to wireless terminals from Applied Energistics 2.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/ae2importexportcard/`**: `recipe`: 3

## Asset Inventory (`assets/`)

- **`assets/ae2/`**: `ae2guide`: 9, `screens`: 4
- **`assets/ae2importexportcard/`**: `textures`: 15, `lang`: 9, `models`: 3

## Recipe Types

- `minecraft:crafting_shaped`: 3

## Top Java Packages

- `com.ultramega.ae2importexportcard.util` (8 classes)
- `com.ultramega.ae2importexportcard.screen` (7 classes)
- `com.ultramega.ae2importexportcard.mixin` (6 classes)
- `com.ultramega.ae2importexportcard.compat.curios` (4 classes)
- `com.ultramega.ae2importexportcard.registry` (4 classes)
- `com.ultramega.ae2importexportcard.compat.appflux` (3 classes)
- `com.ultramega.ae2importexportcard.compat.mekanism` (3 classes)
- `com.ultramega.ae2importexportcard.container` (3 classes)
- `com.ultramega.ae2importexportcard.network` (3 classes)
- `com.ultramega.ae2importexportcard` (1 classes)
- `com.ultramega.ae2importexportcard.compat.ae2wtlib` (1 classes)
- `com.ultramega.ae2importexportcard.config` (1 classes)
- `com.ultramega.ae2importexportcard.item` (1 classes)

## Key Java Classes (Sample)

### config
- `com/ultramega/ae2importexportcard/config/ServerConfig`
- `com/ultramega/ae2importexportcard/util/BlockPickerCardConfig`
- `com/ultramega/ae2importexportcard/util/CardConfigManager`

### menus_screens
- `com/ultramega/ae2importexportcard/container/ArmorSlot`
- `com/ultramega/ae2importexportcard/container/CardPlayerSlot`
- `com/ultramega/ae2importexportcard/container/UpgradeContainerMenu`
- `com/ultramega/ae2importexportcard/screen/BlockPickerAmountScreen`
- `com/ultramega/ae2importexportcard/screen/CuriosSlotPanel`
- `com/ultramega/ae2importexportcard/screen/UpgradeItemButton`
- `com/ultramega/ae2importexportcard/screen/UpgradeScreen`

### items
- `com/ultramega/ae2importexportcard/item/UpgradeHost`
- `com/ultramega/ae2importexportcard/registry/ModItems`

### events
- `com/ultramega/ae2importexportcard/mixin/AbstractContainerScreenAccessor`
- `com/ultramega/ae2importexportcard/mixin/MEStorageMenuMixin`
- `com/ultramega/ae2importexportcard/mixin/MEStorageScreenMixin`
- `com/ultramega/ae2importexportcard/mixin/MinecraftMixin`
- `com/ultramega/ae2importexportcard/mixin/SlotAccessor`
- `com/ultramega/ae2importexportcard/mixin/WirelessTerminalItemMixin`
- `com/ultramega/ae2importexportcard/util/BlockPickerHandler`

### network
- `com/ultramega/ae2importexportcard/network/BlockPickerData`
- `com/ultramega/ae2importexportcard/network/CurioSlotUpdateData`
- `com/ultramega/ae2importexportcard/network/UpgradeUpdateData`

## Nested JarJar Modules

- `META-INF/jarjar/GrandPower-3.0.2.jar` — `grandpower` (8 classes, license: MIT)

