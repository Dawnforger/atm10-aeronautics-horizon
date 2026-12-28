# Dossier: Ars Énergistique (`arseng`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/arseng-2.1.1-beta.jar`
- **SHA-512:** `4d6229c3c4f627e9804b2afdbeb58fedf172c70e8704b0fa91cfc4d5073bb13ede99b71cd35ee397a92b891a4f884b63bead4a7fbcbe8513fbc8f29c786f42c2`
- **Size:** 123,229 bytes
- **Loader:** neoforge | **Version:** 2.1.1-beta
- **License:** LGPLv3.0 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** 90, dkmk100
- **URL:** https://github.com/62832/ArsEnergique
- **Dependencies:** ae2, ars_nouveau
- **Totals:** 40 classes, 2 blockstates, 16 item models, 17 en_us lang keys

## Description

Bringing magic to the digital age.
Adds digital source storage, P2P transport and various other cross-compatibility improvements to Ars Nouveau and AE2.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/ars_nouveau/`**: `tags`: 3
- **`data/arseng/`**: `recipe`: 25, `advancement`: 12, `loot_table`: 2, `tags`: 2
- **`data/minecraft/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/arseng/`**: `models`: 27, `textures`: 12, `lang`: 5, `blockstates`: 2, `ae2guide`: 1

## Recipe Types

- `minecraft:crafting_shapeless`: 12
- `ae2:storage_cell_disassembly`: 10
- `ars_nouveau:enchanting_apparatus`: 3

## Top Java Packages

- `gripe._90.arseng.me.strategy` (8 classes)
- `gripe._90.arseng.part` (6 classes)
- `gripe._90.arseng.definition` (6 classes)
- `gripe._90.arseng.me.cell` (3 classes)
- `gripe._90.arseng.client` (3 classes)
- `gripe._90.arseng.mixin` (3 classes)
- `gripe._90.arseng.me.misc` (2 classes)
- `gripe._90.arseng.me.key` (2 classes)
- `gripe._90.arseng.block` (2 classes)
- `gripe._90.arseng.block.entity` (2 classes)
- `gripe._90.arseng.item` (2 classes)
- `gripe._90.arseng` (1 classes)

## Key Java Classes (Sample)

### events
- `gripe/_90/arseng/me/cell/SourceCellHandler`
- `gripe/_90/arseng/mixin/ScribesTileMixin`
- `gripe/_90/arseng/mixin/WixieCauldronTileMixin`
- `gripe/_90/arseng/mixin/EffectNameMixin`

### block_entities
- `gripe/_90/arseng/client/MESourceJarBlockEntityRenderer`
- `gripe/_90/arseng/block/entity/SourceConverterBlockEntity`
- `gripe/_90/arseng/block/entity/MESourceJarBlockEntity`

### blocks
- `gripe/_90/arseng/block/SourceConverterBlock`
- `gripe/_90/arseng/block/MESourceJarBlock`
- `gripe/_90/arseng/block/entity/SourceConverterBlockEntity`
- `gripe/_90/arseng/block/entity/MESourceJarBlockEntity`
- `gripe/_90/arseng/definition/ArsEngBlocks`

### entities
- `gripe/_90/arseng/block/entity/SourceConverterBlockEntity`
- `gripe/_90/arseng/block/entity/MESourceJarBlockEntity`

### items
- `gripe/_90/arseng/definition/ArsEngItems`
- `gripe/_90/arseng/item/SourceCellItem`
- `gripe/_90/arseng/item/PortableSourceCellItem`

### config
- `gripe/_90/arseng/definition/ArsEngConfig`

