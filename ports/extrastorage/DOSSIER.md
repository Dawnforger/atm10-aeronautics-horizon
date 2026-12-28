# Dossier: ExtraStorage (`extrastorage`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ExtraStorage-1.21.1-5.1.0.jar`
- **SHA-512:** `29e58ba1cf5aff86b10d109a3b4a2bad37516935ecc61006e1427a0d125675ceb9e710a1789a70201908a39f6942de2b99207dc5576910c11ef463c7b389c2cc`
- **Size:** 409,184 bytes
- **Loader:** neoforge | **Version:** 5.1.0
- **License:** GNU AGPLv3 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Edivad99
- **URL:** https://github.com/Edivad99/ExtraStorage/issues
- **Dependencies:** edivadlib, refinedstorage
- **Totals:** 107 classes, 14 blockstates, 32 item models, 46 en_us lang keys

## Description

ExtraStorage adds new blocks to Refined Storage

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 1
- **`data/carryon/`**: `tags`: 1
- **`data/extrastorage/`**: `recipe`: 56, `advancement`: 40, `loot_table`: 14, `advancements`: 3, `tags`: 1
- **`data/mekanism/`**: `tags`: 1
- **`data/refinedstorage/`**: `tags`: 44

## Asset Inventory (`assets/`)

- **`assets/extrastorage/`**: `models`: 47, `textures`: 45, `blockstates`: 14, `lang`: 8

## Recipe Types

- `minecraft:crafting_shaped`: 31
- `extrastorage:upgrade_recipe`: 16
- `minecraft:crafting_shapeless`: 8
- `minecraft:smelting`: 1

## Top Java Packages

- `edivad.extrastorage.autocrafting.advancedautocrafter` (20 classes)
- `edivad.extrastorage.setup` (13 classes)
- `edivad.extrastorage.storage.advancedstorageblock` (10 classes)
- `edivad.extrastorage.data` (7 classes)
- `edivad.extrastorage.advancedexporter` (7 classes)
- `edivad.extrastorage.advancedimporter` (6 classes)
- `edivad.extrastorage.compat.jade` (6 classes)
- `edivad.extrastorage.tools` (4 classes)
- `edivad.extrastorage.data.recipes` (4 classes)
- `edivad.extrastorage.network.to_client` (3 classes)
- `edivad.extrastorage.storage.expandedstoragedisk` (3 classes)
- `edivad.extrastorage.storage` (3 classes)
- `edivad.extrastorage.data.models` (3 classes)
- `edivad.extrastorage.data.loot.pack` (3 classes)
- `edivad.extrastorage.data.advancements` (3 classes)
- `edivad.extrastorage.network.to_server` (2 classes)
- `edivad.extrastorage.network` (2 classes)
- `edivad.extrastorage.data.recipes.builder` (2 classes)
- `edivad.extrastorage` (2 classes)
- `edivad.extrastorage.loottable` (2 classes)

## Key Java Classes (Sample)

### block_entities
- `edivad/extrastorage/autocrafting/advancedautocrafter/AdvancedAutocrafterBlockEntity`
- `edivad/extrastorage/storage/advancedstorageblock/AdvancedStorageBlockBlockEntity`
- `edivad/extrastorage/advancedimporter/AdvancedImporterBlockEntity`
- `edivad/extrastorage/advancedexporter/AdvancedExporterBlockEntity`

### network
- `edivad/extrastorage/network/to_server/AdvancedAutocrafterNameChangePacket`
- `edivad/extrastorage/network/to_server/package-info`
- `edivad/extrastorage/network/to_client/AdvancedAutocrafterNameUpdatePacket`
- `edivad/extrastorage/network/to_client/AdvancedAutocrafterLockedUpdatePacket`
- `edivad/extrastorage/network/to_client/package-info`
- `edivad/extrastorage/network/PacketHandler`
- `edivad/extrastorage/network/package-info`

### events
- `edivad/extrastorage/network/PacketHandler`

### blocks
- `edivad/extrastorage/setup/ESBlocks`

### items
- `edivad/extrastorage/setup/ESItems`

### config
- `edivad/extrastorage/setup/Config`

