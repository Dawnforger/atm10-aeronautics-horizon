# Dossier: Epitaphs (`epitaphs`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/epitaphs-2.2.0_neoforge_1.21.1.jar`
- **SHA-512:** `a40c9c7dffcc3e895c9f94a043170ada56428753afbce04a66298a66820f5248dd7427ddba5d2082587deb8c3266fecbe32b5845b3b53bbd4eebeed389766688`
- **Size:** 233,390 bytes
- **Loader:** neoforge | **Version:** 2.2.0
- **License:** LGPL3.0 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Satherov
- **URL:** https://github.com/SathLabs/Epitaphs/issues
- **Dependencies:** none
- **Totals:** 85 classes, 1 blockstates, 1 item models, 31 en_us lang keys

## Description

A simple grave mod that does just that

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/c/`**: `tags`: 3
- **`data/cataclysm/`**: `tags`: 9
- **`data/epitaphs/`**: `enchantment`: 2
- **`data/ftbchunks/`**: `tags`: 1
- **`data/minecraft/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/epitaphs/`**: `lang`: 3, `models`: 2, `blockstates`: 1

## Top Java Packages

- `dev.satherov.epitaphs.config` (12 classes)
- `dev.satherov.epitaphs.common.container` (9 classes)
- `dev.satherov.epitaphs.common.command` (8 classes)
- `dev.satherov.epitaphs.config.data` (8 classes)
- `dev.satherov.epitaphs` (6 classes)
- `dev.satherov.epitaphs.common.component` (6 classes)
- `dev.satherov.epitaphs.data` (6 classes)
- `dev.satherov.epitaphs.common.data` (5 classes)
- `dev.satherov.epitaphs.compat` (4 classes)
- `dev.satherov.epitaphs.core.event` (3 classes)
- `dev.satherov.epitaphs.data.provider` (3 classes)
- `dev.satherov.epitaphs.data.provider.tags` (3 classes)
- `dev.satherov.epitaphs.util` (3 classes)
- `dev.satherov.epitaphs.client.lang` (2 classes)
- `dev.satherov.epitaphs.common.block` (2 classes)
- `dev.satherov.epitaphs.core.mixin` (2 classes)
- `dev.satherov.epitaphs.core` (1 classes)
- `dev.satherov.epitaphs.core.annotations` (1 classes)
- `dev.satherov.epitaphs.data.pack` (1 classes)

## Key Java Classes (Sample)

### config
- `dev/satherov/epitaphs/EPConfig`
- `dev/satherov/epitaphs/config/ConfigHandlers`
- `dev/satherov/epitaphs/config/ConfigLoader`
- `dev/satherov/epitaphs/config/data/Comment`
- `dev/satherov/epitaphs/config/data/Comments`
- `dev/satherov/epitaphs/config/data/Config`
- `dev/satherov/epitaphs/config/data/ConfigEntry`
- `dev/satherov/epitaphs/config/data/ConfigEnum`
- `dev/satherov/epitaphs/config/data/ConfigHolder`
- `dev/satherov/epitaphs/config/data/Group`
- `dev/satherov/epitaphs/config/data/Range`
- `dev/satherov/epitaphs/core/mixin/ModConfigSpecEnumValueAccessor`

### blocks
- `dev/satherov/epitaphs/common/block/GraveBlock`
- `dev/satherov/epitaphs/common/block/GraveBlockEntity`

### block_entities
- `dev/satherov/epitaphs/common/block/GraveBlockEntity`

### commands
- `dev/satherov/epitaphs/common/command/EPCommands`
- `dev/satherov/epitaphs/common/command/FilesCommand`
- `dev/satherov/epitaphs/common/command/HighlightCommand`
- `dev/satherov/epitaphs/common/command/ListCommand`
- `dev/satherov/epitaphs/common/command/RecoverCommand`
- `dev/satherov/epitaphs/common/command/ResetCommand`
- `dev/satherov/epitaphs/common/command/SaveCommand`
- `dev/satherov/epitaphs/common/command/UUIDCommand`

### menus_screens
- `dev/satherov/epitaphs/common/container/AccessoriesContainer`
- `dev/satherov/epitaphs/common/container/CosmeticArmorContainer`
- `dev/satherov/epitaphs/common/container/CuriosContainer`
- `dev/satherov/epitaphs/common/container/InventoryContainer`
- `dev/satherov/epitaphs/common/container/PlayerContainer`
- `dev/satherov/epitaphs/common/container/SaveContainer`
- `dev/satherov/epitaphs/common/container/ToolBeltContainer`

### events
- `dev/satherov/epitaphs/common/data/DataHandler`
- `dev/satherov/epitaphs/common/data/OfflineHandler`
- `dev/satherov/epitaphs/common/data/OnlineHandler`
- `dev/satherov/epitaphs/common/data/SoulboundHandler`
- `dev/satherov/epitaphs/compat/AccessoriesHandler`
- `dev/satherov/epitaphs/compat/CosmeticArmorHandler`
- `dev/satherov/epitaphs/compat/CuriosHandler`
- `dev/satherov/epitaphs/compat/ToolbeltHandler`
- `dev/satherov/epitaphs/config/ConfigHandlers`
- `dev/satherov/epitaphs/core/event/GraveEvents`
- `dev/satherov/epitaphs/core/mixin/ModConfigSpecEnumValueAccessor`
- `dev/satherov/epitaphs/core/mixin/ServerLevelMixin`

