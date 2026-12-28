# Dossier: MEGA Cells (`megacells`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/megacells-4.11.0.jar`
- **SHA-512:** `1f5c30f5c6516eae20eb3d8502eebc8f3fa43d42815ecd182beea2c244c7dacf450fa0fafa6f6f7ab836d7f68e6de2b2366fbb0eb2938823f3d370217a4e8671`
- **Size:** 1,137,276 bytes
- **Loader:** neoforge | **Version:** 4.11.0
- **License:** LGPLv3.0 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** 90
- **URL:** https://github.com/62832/MEGACells
- **Dependencies:** ae2
- **Totals:** 86 classes, 15 blockstates, 110 item models, 134 en_us lang keys

## Description

ME Greater Accumulation Cells - For when kilobytes just won't do.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/ae2/`**: `tags`: 1
- **`data/c/`**: `tags`: 12
- **`data/megacells/`**: `recipe`: 209, `advancement`: 128, `loot_table`: 15, `tags`: 2, `data_maps`: 1
- **`data/minecraft/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/ae2/`**: `screens`: 5, `textures`: 2
- **`assets/megacells/`**: `models`: 180, `textures`: 90, `ae2guide`: 89, `blockstates`: 15, `lang`: 8

## Recipe Types

- `minecraft:crafting_shapeless`: 87
- `ae2:storage_cell_disassembly`: 65
- `minecraft:crafting_shaped`: 41
- `ae2:crafting_unit_transform`: 7
- `ae2:inscriber`: 4
- `ae2:transform`: 3
- `ars_nouveau:enchanting_apparatus`: 1
- `industrialforegoing:dissolution_chamber`: 1

## Top Java Packages

- `gripe._90.megacells.definition` (13 classes)
- `gripe._90.megacells.misc` (10 classes)
- `gripe._90.megacells.item.cell` (10 classes)
- `gripe._90.megacells.mixin` (6 classes)
- `gripe._90.megacells.item.part` (6 classes)
- `gripe._90.megacells.integration` (5 classes)
- `gripe._90.megacells.integration.appmek` (5 classes)
- `gripe._90.megacells.integration.appliede` (4 classes)
- `gripe._90.megacells.client.render` (4 classes)
- `gripe._90.megacells.block` (4 classes)
- `gripe._90.megacells.menu` (3 classes)
- `gripe._90.megacells.client.screen` (3 classes)
- `gripe._90.megacells.mixin.client` (2 classes)
- `gripe._90.megacells.integration.arseng` (2 classes)
- `gripe._90.megacells.block.entity` (2 classes)
- `gripe._90.megacells` (1 classes)
- `gripe._90.megacells.integration.ae2wt` (1 classes)
- `gripe._90.megacells.integration.appex` (1 classes)
- `gripe._90.megacells.integration.appflux` (1 classes)
- `gripe._90.megacells.integration.appsoul` (1 classes)

## Key Java Classes (Sample)

### block_entities
- `gripe/_90/megacells/mixin/CellWorkbenchBlockEntityMixin`
- `gripe/_90/megacells/integration/appliede/MEGAEMCInterfaceBlockEntity`
- `gripe/_90/megacells/block/entity/MEGAInterfaceBlockEntity`
- `gripe/_90/megacells/block/entity/MEGAPatternProviderBlockEntity`

### items
- `gripe/_90/megacells/definition/MEGAItems`
- `gripe/_90/megacells/item/part/CellDockPart`
- `gripe/_90/megacells/item/part/DecompressionModulePart`
- `gripe/_90/megacells/item/part/MEGAInterfacePart`
- `gripe/_90/megacells/item/part/MEGAPatternProviderPartItem`
- `gripe/_90/megacells/item/part/MEGAPatternProviderPart`
- `gripe/_90/megacells/item/cell/PortableCellWorkbenchTooltipComponent`
- `gripe/_90/megacells/item/cell/MEGAPortableCell`
- `gripe/_90/megacells/item/cell/PortableCellWorkbenchInventory`
- `gripe/_90/megacells/item/cell/PortableCellWorkbenchItem`
- `gripe/_90/megacells/item/cell/BulkCellItem`
- `gripe/_90/megacells/item/cell/BulkCellInventory`
- `gripe/_90/megacells/item/cell/PortableCellWorkbenchMenuHost`

### config
- `gripe/_90/megacells/definition/MEGAConfig`

### blocks
- `gripe/_90/megacells/definition/MEGABlocks`
- `gripe/_90/megacells/block/MEGAPatternProviderBlock`
- `gripe/_90/megacells/block/MEGAPatternProviderBlockItem`
- `gripe/_90/megacells/block/entity/MEGAInterfaceBlockEntity`
- `gripe/_90/megacells/block/entity/MEGAPatternProviderBlockEntity`
- `gripe/_90/megacells/block/MEGACraftingUnitType`
- `gripe/_90/megacells/block/MEGAInterfaceBlock`

### events
- `gripe/_90/megacells/mixin/ItemMenuHostMixin`
- `gripe/_90/megacells/mixin/ItemEntityMixin`
- `gripe/_90/megacells/mixin/AbstractCraftingUnitBlockMixin`
- `gripe/_90/megacells/mixin/CellWorkbenchBlockEntityMixin`
- `gripe/_90/megacells/mixin/client/BuiltInModelHooksMixin`
- `gripe/_90/megacells/mixin/client/CellWorkbenchScreenMixin`
- `gripe/_90/megacells/mixin/CraftingBlockItemMixin`
- `gripe/_90/megacells/mixin/CellWorkbenchMenuMixin`

### menus_screens
- `gripe/_90/megacells/menu/CellDockMenu`
- `gripe/_90/megacells/menu/CompressionCutoffHost`
- `gripe/_90/megacells/menu/PortableCellWorkbenchMenu`
- `gripe/_90/megacells/client/screen/PortableCellWorkbenchScreen`
- `gripe/_90/megacells/client/screen/CompressionCutoffButton`
- `gripe/_90/megacells/client/screen/CellDockScreen`

### network
- `gripe/_90/megacells/misc/SyncCompressionChainsPacket`

### entities
- `gripe/_90/megacells/block/entity/MEGAInterfaceBlockEntity`
- `gripe/_90/megacells/block/entity/MEGAPatternProviderBlockEntity`

